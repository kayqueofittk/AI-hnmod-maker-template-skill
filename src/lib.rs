#![deny(unsafe_code)]

//! Private, phase-one native port of Skin Deep for Sunrise 26.3.
//! The supplied 64x64 skin is converted offline to a compact visible-face voxel table.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};
use std::sync::{LazyLock, Mutex, MutexGuard, OnceLock};

use mod_api::{
    BlockEntityDrawContext, ClientHost, ClientTickPostEvent, DrawContext, Flow, Hooks,
    IPayloadContext, KeyConflictContext, KeyRegistration, ModKeyMappingRef, PayloadId,
    PlayerLoggedInEvent, PlayerLoggedOutEvent, PlayerRef, Registrar, RegistrationContext,
    ServerHost, SettingKey, SettingSpec, ToClient, ToServer, Wire,
};

const MOD_ID: &str = "skindeep";
const TOGGLE_CHANNEL: &str = "skindeep:toggle_form";
const STATE_CHANNEL: &str = "skindeep:form_state";
const TOGGLE_MAPPING_ID: &str = "toggle_swarm";
const DEFAULT_VOXEL_LIMIT: usize = 1024;
const MIN_VOXEL_LIMIT: usize = 128;
const MAX_VOXEL_LIMIT: usize = 2048;
const VOXEL_RECORD_BYTES: usize = 22;
const WHITE_SPRITE: &str = "block/white_concrete";
const FULL_SPRITE_UV: [f32; 4] = [0.0, 0.0, 16.0, 16.0];

static TOGGLE_TOKEN: OnceLock<ToServer<bool>> = OnceLock::new();
static STATE_TOKEN: OnceLock<ToClient<FormState>> = OnceLock::new();
static KEY_MAPPING: OnceLock<Option<ModKeyMappingRef>> = OnceLock::new();
static VOXEL_SETTING: Mutex<Option<SettingKey>> = Mutex::new(None);
static VOXEL_LIMIT: AtomicUsize = AtomicUsize::new(DEFAULT_VOXEL_LIMIT);
static TOUCH_PENDING: AtomicBool = AtomicBool::new(false);
static TOUCH_RECT: Mutex<Option<[f32; 4]>> = Mutex::new(None);
static LOCAL_ENTITY_ID: AtomicU32 = AtomicU32::new(u32::MAX);
static LOCAL_ACTIVE: AtomicBool = AtomicBool::new(false);
static CLIENT_FORMS: LazyLock<Mutex<HashMap<u32, FormState>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));
static SERVER_FORMS: LazyLock<Mutex<HashMap<u128, bool>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));
static SCATTERS: LazyLock<Mutex<HashMap<u32, Scatter>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

#[derive(Clone, Debug, PartialEq, Wire)]
struct FormState {
    entity_id: u32,
    active: bool,
}

#[derive(Clone, Copy, Debug)]
struct Scatter {
    ticks_left: u8,
    strength: f32,
}

#[derive(Clone, Copy)]
struct SkinVoxel {
    x: i8,
    y: i8,
    z: i8,
    face_mask: u8,
    colors: [u32; 6],
}

static SKIN_VOXELS: OnceLock<Vec<SkinVoxel>> = OnceLock::new();

fn skin_voxels() -> &'static [SkinVoxel] {
    SKIN_VOXELS.get_or_init(|| {
        let bytes = include_bytes!("../assets/skindeep/skin_voxels.bin");
        if bytes.len() < 8 || &bytes[0..4] != b"SDV1" {
            return Vec::new();
        }
        let count = u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]) as usize;
        let mut out = Vec::with_capacity(count.min(MAX_VOXEL_LIMIT * 2));
        for record in bytes[8..].chunks_exact(VOXEL_RECORD_BYTES).take(count) {
            let mut colors = [0u32; 6];
            for (face, color) in colors.iter_mut().enumerate() {
                let at = 4 + face * 3;
                *color = (u32::from(record[at]) << 16)
                    | (u32::from(record[at + 1]) << 8)
                    | u32::from(record[at + 2]);
            }
            out.push(SkinVoxel {
                x: record[0] as i8,
                y: record[1] as i8,
                z: record[2] as i8,
                face_mask: record[3],
                colors,
            });
        }
        out
    })
}

fn register_settings(registrar: &mut dyn Registrar) {
    if let Ok(key) = registrar.register_setting(
        SettingSpec::range(
            "voxel_limit",
            "skindeep.configuration.voxel_limit",
            MIN_VOXEL_LIMIT as f64,
            MAX_VOXEL_LIMIT as f64,
            128.0,
            DEFAULT_VOXEL_LIMIT as f64,
        )
        .tooltip("skindeep.configuration.voxel_limit.tooltip"),
    ) {
        *lock(&VOXEL_SETTING) = Some(key);
    }
}

fn refresh_voxel_limit(host: &dyn ClientHost) {
    let key = lock(&VOXEL_SETTING).as_ref().copied();
    let value = key
        .and_then(|key| host.setting_f64(key).ok())
        .unwrap_or(DEFAULT_VOXEL_LIMIT as f64)
        .round()
        .clamp(MIN_VOXEL_LIMIT as f64, MAX_VOXEL_LIMIT as f64) as usize;
    VOXEL_LIMIT.store(value, Ordering::Relaxed);
}

fn send_state(host: &mut dyn ServerHost, recipient: PlayerRef, state: &FormState) {
    if let Some(token) = STATE_TOKEN.get() {
        let _ = token.send(host, recipient, state);
    }
}

fn broadcast_state(host: &mut dyn ServerHost, state: &FormState) {
    let recipients = host.players().server_players();
    for recipient in recipients {
        send_state(host, recipient, state);
    }
}

fn state_for_player(player: PlayerRef, active: bool) -> FormState {
    FormState {
        entity_id: player.entity().id(),
        active,
    }
}

fn toggle_server_form(host: &mut dyn ServerHost, player: PlayerRef) {
    let uuid = player.uuid();
    let active = {
        let mut states = lock(&SERVER_FORMS);
        let active = !states.get(&uuid).copied().unwrap_or(false);
        states.insert(uuid, active);
        active
    };
    let state = state_for_player(player, active);
    broadcast_state(host, &state);
}

fn receive_form_state(state: FormState) {
    if state.active {
        lock(&CLIENT_FORMS).insert(state.entity_id, state.clone());
    } else {
        lock(&CLIENT_FORMS).remove(&state.entity_id);
    }
    if LOCAL_ENTITY_ID.load(Ordering::Acquire) == state.entity_id {
        LOCAL_ACTIVE.store(state.active, Ordering::Release);
    }
}

fn inside(rect: [f32; 4], point: [f32; 2]) -> bool {
    point[0] >= rect[0]
        && point[1] >= rect[1]
        && point[0] <= rect[0] + rect[2]
        && point[1] <= rect[1] + rect[3]
}

fn request_toggle(host: &mut dyn ClientHost) {
    if let Some(token) = TOGGLE_TOKEN.get() {
        let _ = token.send(host, &true);
    }
}

fn update_local_status(host: &dyn ClientHost) {
    if host.local_player().is_none() {
        LOCAL_ENTITY_ID.store(u32::MAX, Ordering::Release);
        LOCAL_ACTIVE.store(false, Ordering::Release);
        return;
    }
    let local_id = LOCAL_ENTITY_ID.load(Ordering::Acquire);
    let active = lock(&CLIENT_FORMS)
        .get(&local_id)
        .is_some_and(|state| state.active);
    LOCAL_ACTIVE.store(active, Ordering::Release);
}

fn tick_scatter_timers() {
    let mut scatters = lock(&SCATTERS);
    scatters.retain(|_, scatter| {
        scatter.ticks_left = scatter.ticks_left.saturating_sub(1);
        scatter.ticks_left > 0
    });
}

fn hash_unit(mut value: u32) -> f32 {
    value ^= value >> 16;
    value = value.wrapping_mul(0x7feb_352d);
    value ^= value >> 15;
    value = value.wrapping_mul(0x846c_a68b);
    value ^= value >> 16;
    (value as f32 / u32::MAX as f32) * 2.0 - 1.0
}

fn scatter_offset(entity_id: u32, voxel: &SkinVoxel, scatter: Option<Scatter>) -> [f32; 3] {
    let Some(scatter) = scatter else {
        return [0.0; 3];
    };
    let seed = entity_id
        ^ (voxel.x as i32 as u32).wrapping_mul(0x9e37_79b9)
        ^ (voxel.y as i32 as u32).rotate_left(9)
        ^ (voxel.z as i32 as u32).rotate_left(19);
    let jitter = [
        hash_unit(seed ^ 0x1b87_3593),
        hash_unit(seed ^ 0x68bc_21eb),
        hash_unit(seed ^ 0x02e5_be93),
    ];
    let mut direction = [
        voxel.x as f32 + 0.5 + jitter[0] * 3.0,
        voxel.y as f32 + 0.5 - 6.0 + jitter[1] * 3.0,
        voxel.z as f32 + 0.5 + jitter[2] * 3.0,
    ];
    let length = (direction[0] * direction[0]
        + direction[1] * direction[1]
        + direction[2] * direction[2])
        .sqrt()
        .max(0.001);
    let envelope = f32::from(scatter.ticks_left) / 20.0;
    let random_radius = 0.25 + (hash_unit(seed ^ 0x4cf5_ad43) + 1.0) * 0.375;
    let distance = scatter.strength * envelope * random_radius * 16.0;
    for axis in 0..3 {
        direction[axis] = direction[axis] / length * distance;
    }
    direction
}

fn voxel_face_corners(
    voxel: &SkinVoxel,
    face: usize,
    offset: [f32; 3],
) -> [[f32; 3]; 4] {
    let x = f32::from(voxel.x) + offset[0];
    let y = f32::from(voxel.y) + offset[1];
    let z = f32::from(voxel.z) + offset[2];
    match face {
        // Winding faces outward; Y grows downward in the vanilla model space.
        0 => [[x, y, z], [x, y, z + 1.0], [x, y + 1.0, z + 1.0], [x, y + 1.0, z]],
        1 => [[x + 1.0, y, z + 1.0], [x + 1.0, y, z], [x + 1.0, y + 1.0, z], [x + 1.0, y + 1.0, z + 1.0]],
        2 => [[x, y, z + 1.0], [x, y, z], [x + 1.0, y, z], [x + 1.0, y, z + 1.0]],
        3 => [[x, y + 1.0, z], [x, y + 1.0, z + 1.0], [x + 1.0, y + 1.0, z + 1.0], [x + 1.0, y + 1.0, z]],
        4 => [[x + 1.0, y, z], [x, y, z], [x, y + 1.0, z], [x + 1.0, y + 1.0, z]],
        _ => [[x, y, z + 1.0], [x + 1.0, y, z + 1.0], [x + 1.0, y + 1.0, z + 1.0], [x, y + 1.0, z + 1.0]],
    }
}

fn draw_swarm_body(
    draw: &mut dyn BlockEntityDrawContext,
    entity_id: u32,
    scatter: Option<Scatter>,
) -> bool {
    let voxels = skin_voxels();
    if voxels.is_empty() {
        return false;
    }
    let limit = VOXEL_LIMIT.load(Ordering::Relaxed).clamp(MIN_VOXEL_LIMIT, MAX_VOXEL_LIMIT);
    let stride = voxels.len().div_ceil(limit).max(1);
    let mut submitted = 0usize;
    let mut complete = true;

    draw.push();
    // The renderer has positioned/yaw-rotated the player. Match the vanilla
    // humanoid model's 24-pixel height and its downward-positive model Y axis.
    draw.translate([0.0, 1.5, 0.0]);
    draw.scale([-1.0 / 16.0, -1.0 / 16.0, 1.0 / 16.0]);
    for (index, voxel) in voxels.iter().enumerate() {
        if index % stride != 0 {
            continue;
        }
        let offset = scatter_offset(entity_id, voxel, scatter);
        for face in 0..6 {
            if voxel.face_mask & (1 << face) == 0 {
                continue;
            }
            if draw.quad(
                WHITE_SPRITE,
                voxel_face_corners(voxel, face, offset),
                FULL_SPRITE_UV,
                voxel.colors[face],
            ) {
                submitted += 1;
            } else {
                complete = false;
            }
        }
    }
    draw.pop();
    complete && submitted > 0
}

#[derive(Default)]
struct SkinDeep;

#[mod_api::sunrise_mod]
impl Hooks for SkinDeep {
    fn register(&self, registrar: &mut dyn Registrar, _context: &RegistrationContext) {
        register_settings(registrar);
        registrar.register_key_mapping(
            KeyRegistration::new(TOGGLE_MAPPING_ID, "key.keyboard.g")
                .label("key.skindeep.toggle_swarm")
                .category("key.categories.skindeep")
                .context(KeyConflictContext::InGame),
        );

        let mut payloads = registrar.payload_handlers();
        let mut channels = payloads.registrar("1");
        let toggle = channels.play_to_server_typed::<bool>(
            PayloadId(TOGGLE_CHANNEL.into()),
            |_toggle, context| {
                let player = context.player().map_err(|error| format!("{error:?}"))?;
                let host = context
                    .server_host()
                    .map_err(|error| format!("{error:?}"))?;
                toggle_server_form(host, player);
                Ok(())
            },
        );
        let _ = TOGGLE_TOKEN.set(toggle);
        let state = channels.play_to_client_typed::<FormState>(
            PayloadId(STATE_CHANNEL.into()),
            |state, _context| {
                receive_form_state(state);
                Ok(())
            },
        );
        let _ = STATE_TOKEN.set(state);
    }

    fn client_player_logging_in(
        &self,
        _host: &mut dyn ClientHost,
        event: &mut mod_api::ClientPlayerLoggingInEvent,
    ) {
        lock(&CLIENT_FORMS).clear();
        lock(&SCATTERS).clear();
        LOCAL_ENTITY_ID.store(event.player_id as u32, Ordering::Release);
        LOCAL_ACTIVE.store(false, Ordering::Release);
    }

    fn player_logged_in(&self, host: &mut dyn ServerHost, event: &mut PlayerLoggedInEvent<'_>) {
        let Some(joined) = host.player(event.player) else {
            return;
        };
        lock(&SERVER_FORMS).entry(joined.uuid()).or_insert(false);
        // Send the joining client a snapshot of every online player's form.
        let roster = host.players().server_players();
        let snapshots: Vec<FormState> = roster
            .iter()
            .map(|player| {
                let active = lock(&SERVER_FORMS)
                    .get(&player.uuid())
                    .copied()
                    .unwrap_or(false);
                state_for_player(*player, active)
            })
            .collect();
        for state in &snapshots {
            send_state(host, joined, state);
        }
        // Existing clients also learn the new player's initial (human) state.
        let state = state_for_player(joined, false);
        let recipients = host.players().server_players();
        for recipient in recipients {
            if recipient.uuid() != joined.uuid() {
                send_state(host, recipient, &state);
            }
        }
    }

    fn player_logged_out(&self, _host: &mut dyn ServerHost, event: &mut PlayerLoggedOutEvent<'_>) {
        lock(&SERVER_FORMS).remove(&event.player);
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _event: &mut ClientTickPostEvent) {
        refresh_voxel_limit(&*host);
        update_local_status(&*host);

        let _ = KEY_MAPPING.get_or_init(|| host.mod_key_mapping(MOD_ID, TOGGLE_MAPPING_ID).ok());
        let key_click = KEY_MAPPING
            .get()
            .and_then(Option::as_ref)
            .is_some_and(|mapping| mapping.consume_click(host).unwrap_or(false));

        let touch_click = TOUCH_PENDING.swap(false, Ordering::AcqRel)
            && host.playing()
            && lock(&TOUCH_RECT)
                .as_ref()
                .is_some_and(|rect| inside(*rect, host.cursor()));
        if (key_click || touch_click) && host.playing() {
            request_toggle(host);
        }
        tick_scatter_timers();
    }

    fn mouse_button_post(
        &self,
        _host: &mut dyn ClientHost,
        event: &mut mod_api::MouseButtonPostEvent,
    ) {
        // Starling's touch-to-pointer bridge reports an accepted tap as left mouse button 0.
        if event.button == 0 && event.pressed {
            TOUCH_PENDING.store(true, Ordering::Release);
        }
    }

    fn render_gui_post(
        &self,
        _host: &dyn ClientHost,
        event: &mut mod_api::RenderGuiPostEvent<'_>,
    ) {
        let draw = &mut *event.draw;
        let [width, _height] = draw.size();
        let rect = [8.0, 8.0, 112.0_f32.min((width - 16.0).max(48.0)), 36.0];
        *lock(&TOUCH_RECT) = Some(rect);
        let active = LOCAL_ACTIVE.load(Ordering::Acquire);
        draw.fill(rect, if active { 0xD02B6B3F } else { 0xD02C3440 });
        draw.fill([rect[0], rect[1] + rect[3] - 2.0, rect[2], 2.0], 0xFF9FE870);
        draw.text(
            if active { "SWARM" } else { "HUMAN" },
            [rect[0] + 10.0, rect[1] + 10.0],
            0xFFFFFFFF,
            true,
        );
    }

    fn living_fall(
        &self,
        _context: &dyn mod_api::LoopContext,
        event: &mut mod_api::LivingFallEvent<'_>,
    ) -> Flow {
        if event.kind != "minecraft:player" || event.distance < 6.0 {
            return Flow::Continue;
        }
        if !lock(&CLIENT_FORMS)
            .get(&event.entity)
            .is_some_and(|state| state.active)
        {
            return Flow::Continue;
        }
        let strength = ((event.distance as f32 - 5.0) * 0.08).clamp(0.12, 0.7);
        lock(&SCATTERS).insert(
            event.entity,
            Scatter {
                ticks_left: 20,
                strength,
            },
        );
        Flow::Continue
    }

    fn render_player_pre(
        &self,
        _host: &dyn ClientHost,
        event: &mut mod_api::RenderPlayerPreEvent<'_>,
    ) -> Flow {
        let entity_id = event.player.id;
        if !lock(&CLIENT_FORMS)
            .get(&entity_id)
            .is_some_and(|state| state.active)
        {
            return Flow::Continue;
        }
        let scatter = lock(&SCATTERS).get(&entity_id).copied();
        if draw_swarm_body(&mut *event.draw, entity_id, scatter) {
            Flow::Cancel
        } else {
            // If the sprite is unavailable or the frame cannot accept the full voxel shell,
            // keep vanilla's player model instead of making the player disappear.
            Flow::Continue
        }
    }
}

# Exemplos Sunrise

Estes são **trechos anotados** da implementação que compila neste repositório, não projetos standalone nem garantia para pins diferentes. A fonte de verdade é `src/lib.rs` junto ao SDK instalado pelo workflow.

## 1. Hook e configuração

Skin Deep registra uma configuração numérica pelo Registrar. O erro de registro é tratado sem travar o carregamento:

```rust
fn register_settings(registrar: &mut dyn Registrar) {
    if let Ok(key) = registrar.register_setting(
        SettingSpec::range(
            "voxel_limit",
            "skindeep.configuration.voxel_limit",
            128.0,
            2048.0,
            128.0,
            1024.0,
        )
        .tooltip("skindeep.configuration.voxel_limit.tooltip"),
    ) {
        *lock(&VOXEL_SETTING) = Some(key);
    }
}
```

O valor é lido no hook de tick cliente e limitado novamente antes do uso. Veja `register_settings`, `refresh_voxel_limit` e `client_tick_post` em `src/lib.rs`. Chaves de tradução/configuração e limite devem ser alterados em conjunto.

## 2. Payload tipado cliente-servidor

O projeto separa a solicitação de alternância (client → server) do estado replicado (server → clients):

```rust
let mut payloads = registrar.payload_handlers();
let mut channels = payloads.registrar("1");
let toggle = channels.play_to_server_typed::<bool>(
    PayloadId("skindeep:toggle_form".into()),
    |_toggle, context| {
        let player = context.player().map_err(|error| format!("{error:?}"))?;
        let host = context.server_host().map_err(|error| format!("{error:?}"))?;
        toggle_server_form(host, player);
        Ok(())
    },
);
let _ = TOGGLE_TOKEN.set(toggle);
```

O pacote do estado implementa `Wire`; cada cliente atualiza sua cópia ao receber o payload. A implementação completa, incluindo joins, snapshots e recipients, fica em `src/lib.rs` (`FormState`, `player_logged_in`, `receive_form_state`). Não confie em estado local do cliente para autoridade de jogo.

## 3. Render substitutivo com fallback

Um hook cancelável só deve cancelar o modelo vanilla depois que o substituto foi aceito. Skin Deep faz assim:

```rust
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
        // Mantém o desenho vanilla quando a substituição falha.
        Flow::Continue
    }
}
```

`draw_swarm_body` retorna `true` apenas se submeteu pelo menos um quad e nenhum quad da casca selecionada falhou. O sprite é `block/white_concrete`; sua textura branca é tingida pelas cores RGB calculadas do skin. Mesmo uma API de render que compile pode estar usando sprite/UV/transformação errados: teste o resultado no jogo antes de considerar o efeito concluído.

## 4. Hook de GUI pós-render

O callback existente usa o draw context recebido pelo evento e não assume acesso a widgets internos do Starling:

```rust
fn render_gui_post(
    &self,
    _host: &dyn ClientHost,
    event: &mut mod_api::RenderGuiPostEvent<'_>,
) {
    let draw = &mut *event.draw;
    let [width, _height] = draw.size();
    let rect = [8.0, 8.0, 112.0_f32.min((width - 16.0).max(48.0)), 36.0];
    draw.fill(rect, 0xD02C3440);
    draw.text("HUMAN", [rect[0] + 10.0, rect[1] + 10.0], 0xFFFFFFFF, true);
}
```

O retângulo de toque e o texto completo `HUMAN`/`SWARM` estão no fonte real. Input global pode ter limitações de coordenada/toque; o exemplo não substitui testes no dispositivo.

## Antes de copiar

1. Confirme as assinaturas e os nomes no SDK do pin escolhido; não copie um evento de outro release.
2. Renomeie todas as chaves, ids, canais e namespace de forma consistente.
3. Rode `cargo sunrise-mod check` e `cargo sunrise-mod build`.
4. Se a saída cancelar algo vanilla, adicione fallback e teste com um jogador/entidade sem o efeito e com o efeito ativo.
5. Leia [`docs/MOD_AUTHORING_GUIDE.md`](../docs/MOD_AUTHORING_GUIDE.md) e [`docs/AI_MODDING_PROMPT.md`](../docs/AI_MODDING_PROMPT.md).

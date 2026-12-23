# Mod creation and conversion playbook

Use this workflow whether starting from a feature idea or porting an existing Java/Fabric/Forge/NeoForge mod to native Starling/Sunrise. Conversion is a redesign against another API, not a mechanical source-language translation.

## Phase 0 — permission, target, and scope

- Confirm the user has permission to modify/port the source and redistribute any code or assets. A public GitHub repository or a locally supplied JAR does not by itself grant reuse rights.
- Record target Starling release, Minecraft/engine version, Sunrise commit and SDK/API version, Rust toolchain, and intended platforms (client/server/both).
- Find the matching official docs and SDK first. Use [GitHub resources](GITHUB_RESOURCES.md) for discovery, then verify the exact commit/tag.
- Ask for a feature list and acceptance criteria. Separate must-have behavior from optional polish and identify what can only be tested on-device.
- Keep the project private when its source, assets, or upstream license requires it. Do not commit game JARs, third-party mod archives, credentials, or generated build output.

## Phase 1 — inventory the original mod

For each requested feature, create a small table or checklist containing:

- player-visible behavior and triggering conditions;
- old-loader entrypoints, event hooks, mixins/coremods, registries and lifecycle;
- state ownership: client-only, server-authoritative, synchronized, saved, or derived;
- configuration, keybindings, commands, screens and permissions;
- network packets, payload schemas and compatibility expectations;
- textures, models, sounds, translations, data files and resource identifiers;
- dependencies on other mods, game internals, reflection or version-specific code;
- original tests and important edge cases.

Do not infer behavior from a class name alone. Read source when licensed and available; otherwise use only material the user is authorized to provide and mark reverse-engineered assumptions as uncertain.

## Phase 2 — map features to Sunrise

For every feature, map the old mechanism to the closest documented Sunrise capability:

| Concern | Questions to resolve |
| --- | --- |
| Lifecycle/events | Which `Hooks` or part callback runs at the correct time? Is the signature in the pinned SDK? |
| Registries/content | Does the target API expose the needed registry and required capability? |
| Client/server | Which side owns the truth? Does the manifest/package declare the right side? |
| Networking | What typed payload is needed? How are IDs/versioning, validation, recipients and login snapshots handled? |
| Rendering/input | Is there a supported render/input callback? Can the default safely remain if a custom path fails? |
| Assets | Which resource roots, namespaces, casing, formats and conversion tools are accepted by this pin? |
| Persistence/config | Which host APIs exist, what is saved, and how are defaults/migrations handled? |
| Dependencies | Is a dependency available as a native mod/API, or must the feature be redesigned? |

A Fabric event, Forge event, Mixin, Java interface, or Minecraft class does not automatically have a 1:1 Sunrise equivalent. If the capability is absent, propose a simpler supported design, isolate an unresolved dependency, or report that the feature cannot currently be ported—do not silently fake the behavior.

## Phase 3 — design the native implementation

- Define stable mod IDs, namespaced resource IDs, payload IDs and config keys before implementation.
- Keep server-authoritative state on the server. Validate client requests and payload fields; never treat rendering callbacks as gameplay authority.
- Model state explicitly with Rust structs/enums and the serialization support exposed by the exact SDK. Plan initial snapshots, joins/leaves and disconnect cleanup where synchronization is needed.
- Keep hooks fast and predictable. Avoid disk/network IO in frame callbacks; precompute or cache data outside hot paths.
- Convert assets at build time only when needed and legally permitted. Keep source inputs, conversion steps, outputs and tests documented. Validate resource names with `cargo sunrise-mod check`.
- For replacement rendering, submit the replacement successfully before cancelling vanilla. Provide a fallback, check draw failures and test first-person/third-person/remote cases separately.
- Minimize unsafe behavior; preserve vanilla behavior for unsupported entities, missing assets, bad settings and failed requests.

## Phase 4 — implement a vertical slice

Build one complete, small feature first: registration → activation/input → state update → rendering/effect → cleanup. Validate each boundary before adding more features. Then expand incrementally; compile after meaningful changes rather than porting the whole mod in one pass.

Examples in this guide repository intentionally cover only Rust variables. For actual mod APIs, use version-matched official docs and verified GitHub sources, not a fabricated sample.

## Phase 5 — compile and test

From the actual mod project root, with the toolchain matching its Sunrise pin:

```sh
export SUNRISE_COMMIT="REPLACE_WITH_COMPATIBLE_COMMIT"
cargo install \
  --git https://github.com/sunrise-org/sunrise \
  --rev "$SUNRISE_COMMIT" \
  --locked \
  cargo-sunrise-mod

cargo sunrise-mod check
cargo sunrise-mod build
```

Read the pinned tool's output to find the package. Check the exact Starling release's import format; do not assume renaming `.smod` to `.hnmod` is valid unless verified. Keep CI pinned to the same Rust and Sunrise revisions and upload only the checked build output.

Then import and enable the mod in Starling and use **Mods → Compile** where the target release supports it. Restart and test in the actual game. A successful `check`, `build`, or CI artifact proves neither app import nor gameplay.

## Phase 6 — test matrix

At minimum, test relevant combinations from this list:

- clean startup, mod enabled/disabled, missing optional assets/dependencies;
- client-only, server-only, integrated and multiplayer contexts as applicable;
- join, rejoin, leave, death/respawn, dimension/world changes and reconnect;
- default and boundary configuration values, invalid user input and missing settings;
- normal and unusual entities/items/world states; spectator/creative/survival if relevant;
- low-end device performance, frame-time cost and high-entity counts for client features;
- package import, Starling's own Compile flow, next launch and uninstall/disable path;
- behavior when a hook/API call refuses work or returns an error.

Automate pure logic and resource conversion where practical. Keep a manual device checklist for behavior the host test environment cannot reproduce.

## Phase 7 — report the port honestly

Document feature-by-feature status as `ported`, `redesigned`, `not supported`, or `not tested`. List API differences, source/asset provenance, permissions, build commit, exact commands, artifact location and device-test evidence. Never claim complete conversion because the project compiles; state known gaps and the next safe test.

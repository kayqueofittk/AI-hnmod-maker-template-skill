# GitHub resources for Starling/Sunrise modding

This is a curated list of GitHub sources relevant to researching, creating, and converting native mods. It is not an exhaustive list of every mod. **Official, version-matched sources outrank community examples.** A public repository is not automatically compatible or licensed for copying.

## Official sources — start here

- [Starling](https://github.com/starling-client/starling) — Android client repository. Check the exact release/tag used by the target device; the default branch may be ahead of a released app.
- [Starling native-mod guide for v0.9.3](https://github.com/starling-client/starling/blob/v0.9.3/docs/starling-native-mods.md) — release-specific app workflow, including the native Mods/Compile flow documented for that tag.
- [Starling v0.9.3 source tree](https://github.com/starling-client/starling/tree/v0.9.3) — use the tag as a starting point when matching an installed release; confirm the APK version and commit independently.
- [Sunrise](https://github.com/sunrise-org/sunrise) — engine, mod API, documentation, CLI and SDK history. Pin source inspection to the exact commit required by the target app.
- [Sunrise modding documentation](https://github.com/sunrise-org/sunrise/tree/main/docs/modding) — general concepts and how-to pages. `main` changes over time, so use a commit/tag URL for production work.
- [Sunrise hook-writing guide](https://github.com/sunrise-org/sunrise/blob/main/docs/modding/src/start/writing-hooks.md) — general hook concepts; verify signatures against the pinned SDK.
- [Sunrise model-drawing guide](https://github.com/sunrise-org/sunrise/blob/main/docs/modding/src/how-to/client/model-drawing.md) — general rendering concepts; rendering APIs are version-sensitive.
- [Sunrise releases](https://github.com/sunrise-org/sunrise/releases) — inspect SDK tags and release notes. Match the tag to the target Starling build; do not treat the newest SDK as universally compatible.

## Community projects — inspiration only

These repositories have been identified as Horizon/Starling-related tools or Rust mod sources. Horizon and Starling releases/variants can differ; APIs, pins, completeness and licenses are not guaranteed to match. Inspect each before using it.

### Catalogues, tools and conversion projects

- [horizon-rust/horizon-mods](https://github.com/horizon-rust/horizon-mods) — a reviewed mods/modpacks/resource-packs collection. Useful for discovering projects, not as an API contract.
- [GUNNA-at/horizon-mod-translator](https://github.com/GUNNA-at/horizon-mod-translator) — describes itself as a NeoForge-to-Horizon mod translator. Treat it as an experimental conversion aid: audit generated Rust, dependencies, behavior, license and target SDK; do not assume universal automatic conversion.
- [kojitojacobe/starling-devtools](https://github.com/kojitojacobe/starling-devtools) — experimental developer tools and technologies for Starling mods; not the official Sunrise SDK.

### Native mod implementations to study

- [BRONX-BR01/rim-starling-port](https://github.com/BRONX-BR01/rim-starling-port) — personal mod port described by its repository as targeting Starling v0.9.1; older target than v0.9.3.
- [OlaHulleberg/create-sunrise](https://github.com/OlaHulleberg/create-sunrise) — a pure-Rust native port of Create for Horizon; inspect its current branch and pin.
- [leanwrldd/Create-Horizon](https://github.com/leanwrldd/Create-Horizon) — another Rust Create rewrite targeting Horizon; compare architecture and license rather than assuming compatibility.
- [keksi2k/horizonmatica](https://github.com/keksi2k/horizonmatica) — native schematic/building tools; useful as a large feature-set reference.
- [d3grando/treefall](https://github.com/d3grando/treefall) — native gameplay feature with a settings page; useful for studying a smaller mod's scope.
- [Px228-Da-Da/horizon-worldmap](https://github.com/Px228-Da-Da/horizon-worldmap) — native world-map project; inspect its world-data and UI approach.
- [wyddy7/minecraft-spider-man-rust](https://github.com/wyddy7/minecraft-spider-man-rust) — movement-focused native mod; inspect for input/physics patterns and safety.
- [JKearnsl/voice-chat](https://github.com/JKearnsl/voice-chat) — client voice-chat implementation; check native dependencies and platform support.
- [rzlx217-lgtm/Tachyon](https://github.com/rzlx217-lgtm/Tachyon) — a Horizon Rust fork/combined project; check which upstream versions its code follows.
- [AkibaCat/LiquidBounce-Rust](https://github.com/AkibaCat/LiquidBounce-Rust) — Rust Minecraft project that may offer implementation ideas; verify whether its platform and API are relevant before borrowing patterns.

## How to evaluate a GitHub source

Before relying on a repository:

1. Check the exact URL, owner, default branch, last relevant commit, tags and release notes.
2. Read its license. Do not copy code, art, JARs, packaged mods or assets unless permitted.
3. Identify the target game/app version, Sunrise commit, SDK/API version, Rust version and mod-tool version.
4. Find the actual manifest, CI workflow and compile commands. A README claim or green build from another version is not proof for your target.
5. Confirm hook signatures, event data, resource paths, serialization and side constraints in the SDK for your pin.
6. Prefer tiny patterns that are easy to validate. Treat a full mod as a design reference, not a drop-in dependency.
7. Record source URL, commit/tag, what was reused conceptually, and any compatibility caveat in the new project's notes.

## GitHub search shortcuts

Search results are discovery aids and may include unrelated or outdated projects:

- [Repositories: Starling native mods](https://github.com/search?q=starling+native+mod&type=repositories)
- [Repositories: Horizon Rust Minecraft mods](https://github.com/search?q=Horizon+Rust+Minecraft+mod&type=repositories)
- [Code: `sunrise-mod.toml`](https://github.com/search?q=%22sunrise-mod.toml%22&type=code)

Always validate what a search result actually contains before citing it or basing a port on it.

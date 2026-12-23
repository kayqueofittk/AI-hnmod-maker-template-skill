# Starling Native Modding Guide

This repository is a **documentation-only reference** for planning and compiling native mods for Starling with Sunrise. It intentionally contains no mod implementation, assets, or packaged mod artifacts.

## Read this first

- [AI prompt for a new Starling mod task](docs/AI_MODDING_PROMPT.md)
- [Authoring and compilation guide](docs/MOD_AUTHORING_GUIDE.md)
- [Mod creation and conversion playbook](docs/CONVERSION_PLAYBOOK.md)
- [Curated GitHub repositories and official references](docs/GITHUB_RESOURCES.md)
- [Rust variable examples](examples/README.md)

## Build overview

For a real mod project that has a valid `sunrise-mod.toml` and Rust source:

```sh
cargo sunrise-mod check
cargo sunrise-mod build
```

Use the Rust toolchain and `cargo-sunrise-mod` revision compatible with the exact Sunrise SDK pin in that project. `check` validates the project and its generated metadata; `build` creates the Sunrise package. These commands do **not** compile Starling itself or prove the mod works on a device.

To test in Starling, follow the import flow for the exact app version, enable the mod, use **Mods → Compile** if that version provides it, then restart and test in-game. Packaging/import and compiling the game with active mods are separate steps.

## Repository contents

```text
README.md                     overview and build commands
docs/AI_MODDING_PROMPT.md     reusable instructions for an AI coding agent
docs/MOD_AUTHORING_GUIDE.md   version-aware compile guide
docs/CONVERSION_PLAYBOOK.md   create/convert workflow and testing advice
docs/GITHUB_RESOURCES.md      official sources and community repositories
examples/README.md            Rust variable syntax only
```

The guide is version-aware by design: confirm the target Starling release, Minecraft/engine version, Sunrise commit, published SDK, and required Rust toolchain before applying commands. Never assume one pin or API works for every release.

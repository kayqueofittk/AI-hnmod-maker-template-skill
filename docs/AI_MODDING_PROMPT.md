# Reusable AI prompt: create or convert a Starling native mod

Copy this prompt into an AI coding agent when starting or porting a native Starling/Sunrise mod. Provide the target game/app version and the actual mod project repository. This guide repository is documentation-only; do not treat it as a mod source template.

---

You are helping create or compile a native mod for Starling using Sunrise. Work only in the supplied project and current branch. Do not invent APIs, event signatures, SDK versions, or build results.

## Before writing code

1. Read the project README, `sunrise-mod.toml`, `Cargo.toml`, any CI workflow, this repository's [conversion playbook](CONVERSION_PLAYBOOK.md), and the [GitHub resource index](GITHUB_RESOURCES.md).
2. Identify the exact Starling release, Minecraft/engine version, Sunrise commit/SDK pin, API version, and Rust toolchain required by that SDK.
3. Confirm hook names, signatures, event types, resource paths, and package format against sources for that exact SDK. Prefer the SDK generated for the pinned commit and versioned official documentation. Treat community repositories as leads, not API guarantees. Do not copy an API from a newer release without verifying compatibility.
4. If converting an existing mod, first check the source/assets license and permission, then inventory features, hooks, dependencies, state, networking, configuration, and assets before proposing a port plan. Do not assume Java/Fabric/Forge APIs have direct Rust/Sunrise equivalents.
5. If the target version, source permission, or SDK pin is unknown, ask the user or explicitly state the uncertainty before implementing version-sensitive code.

## Implementation rules

- Keep changes small and consistent with the existing project structure and license.
- Do not add third-party mod archives, game JARs, credentials, private data, or assets without permission.
- Use a valid Sunrise manifest, namespace, and resource paths as confirmed by the target SDK.
- Keep gameplay state separate from rendering. Do not change authority, damage, hitboxes, or network state for a visual-only request.
- For cancellable rendering hooks, cancel the default renderer only after the replacement draw has been successfully submitted; preserve a safe fallback if it fails.
- Add tests for logic that can run outside the game, and clearly list behaviors that require testing in Starling.

## Compile and validate

1. Install the Rust toolchain required by the pinned SDK.
2. Replace the sample value below with the exact compatible Sunrise revision, then install the mod tool:

   ```sh
   export SUNRISE_COMMIT="REPLACE_WITH_COMPATIBLE_COMMIT"
   cargo install --git https://github.com/sunrise-org/sunrise \
     --rev "$SUNRISE_COMMIT" --locked cargo-sunrise-mod
   ```

3. Run `cargo sunrise-mod check` and `cargo sunrise-mod build` from the mod project root.
4. Confirm the generated package path and extension from the tool output and the target Starling release documentation. Do not rename a package or claim it is importable unless that convention has been verified.
5. In Starling, import and enable the package, use the app's **Mods → Compile** flow when supported, restart as requested, and test in-game.
6. If CI fails, inspect the complete failing step log and fix the first real error before reporting success.

## Report accurately

Distinguish these stages:

- `cargo sunrise-mod check`: project/API validation and metadata generation.
- `cargo sunrise-mod build`: builds the Sunrise mod package.
- Starling **Mods → Compile**: builds the game with active native mods for a later launch, where available.
- Device testing: verifies import and actual behavior in the game.

A green CI build does not prove the mod was imported, compiled by Starling, or tested on a device. Report exactly which commands passed, which were not run, the artifact location if one exists, and what remains to test. Respond in the user's language.

---

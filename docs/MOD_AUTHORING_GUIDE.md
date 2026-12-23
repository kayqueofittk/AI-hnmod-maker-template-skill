# Authoring and compiling native Starling mods

This guide covers the general compile path. For a feature inventory and porting workflow, see the [conversion playbook](CONVERSION_PLAYBOOK.md); for official documentation and community code links, see [GitHub resources](GITHUB_RESOURCES.md). Sunrise APIs and package conventions are versioned: always use the Sunrise SDK, documentation, and Rust toolchain compatible with the target Starling release.

## 1. Confirm the target

Before compiling, record:

- Starling release and Minecraft/engine version;
- compatible Sunrise commit and published SDK, if available;
- API version and side (`client`, `server`, or both) required by the project;
- Rust toolchain specified by the pinned Sunrise revision;
- package extension and import steps supported by the target Starling release.

Do not assume the newest Sunrise SDK works with an older Starling build. If no matching published SDK exists, treat any nearby pin as provisional and document the limitation.

## 2. Prerequisites

You need:

- Rust and Cargo, installed with the version required by the Sunrise pin;
- the mod project with its `sunrise-mod.toml`, `Cargo.toml`, and Rust source;
- network access for installing the version-pinned mod tool and SDK dependencies.

The repository containing this guide intentionally is not itself a mod project, so the commands below must be run from the root of an actual mod project.

## 3. Install the compatible mod tool

Set `SUNRISE_COMMIT` to the exact compatible Sunrise commit from the mod project's manifest or release notes, then install the tool from that revision:

```sh
export SUNRISE_COMMIT="REPLACE_WITH_COMPATIBLE_COMMIT"
cargo install \
  --git https://github.com/sunrise-org/sunrise \
  --rev "$SUNRISE_COMMIT" \
  --locked \
  cargo-sunrise-mod
```

Use the exact revision required by your target. Do not replace it with `main` or a guessed release.

## 4. Check and build the package

From the mod project root:

```sh
cargo sunrise-mod check
cargo sunrise-mod build
```

- `check` validates the mod against its SDK and generates/validates mod metadata.
- `build` compiles and packages the mod. The tool commonly writes a Sunrise `.smod` under `target/sunrise-mod/`; verify the exact path in the command output for your tool revision.
- Do not hand-write generated metadata such as `uses.json` when the tool owns it.

If a command fails, read the complete compiler/tool output. Resolve API errors against the pinned SDK, not against examples from an unrelated version. Re-run both commands after fixes.

## 5. Import and compile in Starling

Building the mod package and compiling Starling with that mod are separate steps:

1. Find the package extension and local import flow documented for the exact Starling version. Some Starling workflows use `.hnmod`; do not assume every Sunrise build output can be imported just by changing its filename.
2. Import the package and enable the mod in the app.
3. In the Starling **Mods** screen, use **Compile** if the target release exposes it. This asks Starling to build a game library with the active native mods for the next launch; it is not the same as `cargo sunrise-mod build`.
4. Restart as prompted and test the feature in-game.
5. For multiplayer behavior, test both server and client placement as required by the mod's side and networking design.

The UI labels and package flow may change. Check the app's documentation for the installed release. A CI build does not prove the package imports or runs on a device.

## 6. Optional CI outline

A project's GitHub Actions workflow can install the pinned Rust version and `cargo-sunrise-mod`, then run `cargo sunrise-mod check` and `cargo sunrise-mod build`. Upload only the actual generated package. If the app expects a different extension or wrapper, implement it only after verifying the target release's documented format and validating the resulting archive.

Keep credentials out of workflow files. Use GitHub Actions permissions only as needed, and avoid publishing private mod source/artifacts to public repositories.

## 7. Troubleshooting checklist

- Confirm the workflow checked out the intended branch and manifest.
- Confirm the Rust version and Sunrise commit match the project pin.
- Read the first substantive error in the full log; warnings later in the log may be unrelated.
- Check resource IDs and namespaces against the pinned API's validation rules.
- Verify the build output exists and is non-empty before uploading it.
- Treat runtime/render failures as untested even when compilation succeeds; use safe fallbacks and validate in Starling.

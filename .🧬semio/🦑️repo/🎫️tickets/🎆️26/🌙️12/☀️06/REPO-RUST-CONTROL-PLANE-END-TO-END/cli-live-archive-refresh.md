# CLI metadata refresh against the current source

The q9 source and archived metadata have an image-aware Stage placement, session sandbox reclaimer and Cargo unit-hash reclaim API. The current CLI matches the directory-era definitions. The physical unit-hash comparison in `20261217T000011612Z-75372-r0zhse` found `Request.request` and the five-argument reclaim function in the current source, replacing the q9 `Flow` and six-argument reclaim. The earlier Stage and session evidence is in [the archive contract audit](cli-stage-session-archive-contract.md).

The [ticket metadata preflight](cli-integration-preflight.py) compiles the current Stage lock, agent sessions and Cargo unit hashes against their recorded q9 dependency identities. It hashes both physical archive members against their receipts and requires each selected dependency to match the recorded stable Rust version hash. The current Cargo collector must also be refreshed because its public `Done.collection` exposes the unit-hash crate identity. Keeping the q9 collector alongside the rebuilt unit-hash crate produced two `E0308` diagnostics in `20261217T000131035Z-76776-hpfogy` after all three planned metadata refreshes passed. Live source confirmed the exposed Cargo collector type in `20261217T000207230Z-77267-50kg56`.

The bounded preflight uses one 768 MB Repo reservation and the physical pinned Rust compiler with metadata-only output. Only those direct archive overrides are added. It changes no product source, cache declaration, mounted data or Cargo lock file.

Run `20261217T000252395Z-77797-7iw2z0` refreshed all four live crates and completed the entire CLI library preflight with exit 0. The CLI compiler emitted warnings and no errors. The preflight establishes source and dependency type compatibility without compiling a release binary or executing native commands.

The expanded preflight also checks both declared binary targets. The current manifest selects `repo` at `🚪️entrypoint/🦀️.rs` and `repo-dispatch` at `🚦️dispatcher/🦀️.rs`, with edition 2021 and no required features. The compiled package uses the retained `OUT_DIR` containing `build-verbs.rs` and `build-help.rs`. The current build script and generators add no compiler cfg or environment values, consistent with the q9 package build event in `20261217T001359571Z-95893-mtxp0d`.

Run `20261217T001445524Z-96766-qsv3hl` passed the live library and both binary targets with exit 0. The pinned compiler checked the default macOS arm64/Unix paths with `--crate-type=bin --emit=metadata` and explicit manifest package and binary environment. The `repo` entrypoint imported the newly refreshed CLI library. The `repo-dispatch` entrypoint checked its installation, MCP front and profiling dependencies under the same package extern set. No target was linked or executed. The exact retained cut's official Cargo check remains separate.

The local repeat command from the repository root uses the existing ticket directory as `ticket`.

```sh
SEMIO_REPO_SELF_REINSTALL=off repo capacity run --memory=768 --jobs=1 --language=en -- \
  "$PWD/.cache/b/t/m/python/interpreters/cpython-3.14.4-macos-aarch64-none/bin/python3.14" -B \
  "$ticket/cli-integration-preflight.py" . .cache/b/r/m/u/l/q1f56a7/release/build \
  /Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc
```

# Lane PNT result (wave 12/11)

## Done
- Built the companion-crate move first (paint and tiled-map oracle tests moved, testkit features, runner scripts). Then WSP reported that 🧰️framework is its own Cargo workspace. Checked: `🧰️framework/Cargo.toml` already lists `🗺️surface/🎨️paint/📦️packages/🦀️rust` and `🗺️surface/🗺️tiled-map/📦️packages/🦀️rust` as members, so their image/kurbo dev-deps resolve there. Per the coordinator, I fully reverted my move.
- Reverted: framework Cargo.toml/Cargo.lock, paint and tiled-map Cargo.toml and project.json, the four edited test files and both testkit blocks (restored from HEAD; diffs were mine alone), and removed both companion dirs and both new script.ts files. `git status` shows no remaining change from this lane (the paint compositing/🦀️.rs edit is a peer's).
- Net result: no source change. The earlier `-p semio-framework-surface-paint --tests` failure was an artifact of running under the root workspace, which excludes 🧰️framework (LCK's root cause); the in-crate oracle tests stay.

## Verified-by
- Membership checked in 🧰️framework/Cargo.toml (lines 403, 407). Not run to green: `repo cargo -- test --manifest-path <paint Cargo.toml> -p semio-framework-surface-paint --lib` (framework workspace) twice failed in `semio-framework-pixels-codecs`: `unresolved import component::PagedRaster` (🔲️pixels/🎞️codecs/.../🦀️.rs:4; PagedRaster lives in ♻️retirement/🖼️image). That is a peer's in-flight pixels edit, not the surface crates.

## Not done
- Paint/tiled-map `--tests` compile and test result are unproven. Re-run after pixels-codecs compiles: `repo cargo --store=shared --configuration=prototype -- test --manifest-path <crate Cargo.toml> -p semio-framework-surface-paint -p semio-framework-surface-tiled-map` (or `repo cargo -p ...` once the WSP rewrite is installed).

# fem-2d editor source-boundary split (dec07)

Gate: `[package.metadata.semio.rust-source-boundary]` (maxSourceBytes=262144, maxSourceFiles=32) in the crate manifest, measured by
`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🦀️crates/🦀️.rs` over the module closure of the lib/test targets.

Offender: `semio-s-artifact-fem-2d-editor` (`✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/📦️packages/🦀️rust`), 269,916 bytes.

Fix: the three result commands (set-result-animation, result-animation-tick, set-result-display; about 28 KB of source, they have no dependency on the play app)
moved into a new sibling crate `semio-s-artifact-fem-2d-editor-result-commands` (`🎮️commands/🎞️results/📦️packages/🦀️rust`), same pattern as the existing
`🎮️commands/📦️packages` crate. Source files stay where they are (path-attribute modules); the editor crate explicitly re-exports the three modules
at the same module path, so callers and tests are unchanged. Limit not raised.

Changed files (under `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/`):
- `Cargo.toml` (workspace member + workspace dependency)
- `🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/📦️packages/🦀️rust/Cargo.toml` (dependency)
- `🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/📦️packages/🦀️rust/🦀️.rs` (three modules replaced by re-export)
- new: `🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎮️commands/🎞️results/📦️packages/🦀️rust/{Cargo.toml,🦀️.rs}`

Status: gate re-run (repo capacity run ... test -p semio-s-artifact-fem-2d-editor --lib --no-run) started; log /tmp/claude-1000/s/602229083520/scratchpad/b1.log, was still compiling at handback. Estimated closure 275,675 -> about 247,000 raw by my script (gate's own figure was 269,916 -> about 241,000 expected). Not yet verified by the compiler.

Update: first compile (43 min) passed the source-boundary gate for the editor crate but failed in the new crate for missing dependencies (semio-framework, dsl-record, dsl-record-derive, editor-panels, fem-2d-model, fem-analyses-model). These were added to the new crate's Cargo.toml. Second compile (`b2.log` in the scratchpad) was started and was still running at handback; rerun the same command to confirm.

Update 2:
- build-owners.json: registered the proper way with `repo ./📜️script.ts verify build-owners sync` (added 9 rows including `semio-s-artifact-fem-2d-editor-result-commands`; law passed).
- Lock files: hub, fem/2d and fem/3d Cargo.lock all list the crate (refreshed by the coordinator).
- Second compile (b2) was killed with exit 137 by the host memory warden during the snapshot phase; a retry I had just started (b3) was stopped on the coordinator's instruction. No compile verification yet. Per instruction, no further cargo compile or test until the coordinator says so. To verify later: `repo capacity run --memory=3000 -- repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-fem-2d-editor --lib --no-run`, then the same without --no-run.

## Verification (coordinator, 2026-12-07)

`repo capacity run --memory=3000 -- repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-fem-2d-editor --lib`: the source-boundary gate passed and the build compiled. The test run reported 23 passed and 0 failed (14m37s, snapshot sha256:e839a53b4d1f).

# Limits fixes 2026-12-04 (status: consistent, locks hand-patched, compile left to the frozen Play release)

Host capacity was starved by the Play build (cargo and test-file requests waited 900 s for a grant), so no compile, test or lock regeneration finished. Everything below is unverified.

## 1. Crate carves (live edits, manifests and build-owners updated; Cargo.lock NOT regenerated)
- bitmap: new `semio-s-artifact-wfc-bitmap-fill` (editor/🎭️modes/✏️edit/🛠️tools/🌡️fill/📦️packages/🦀️rust). `definition`/`run_definition` take the output window id, `from_request` is generic over `ArtifactApp<Snapshot = BitmapSnapshot>`. Host mirror re-exports `fill`.
- 3d: new `semio-s-artifact-wfc-3d-fill` (📑️fill). Same parameterisation (preview window), `build_tool_run_job` generic, `WFC_3D_DEFAULT_RELATION` now owned by fill and re-exported by command-vocabulary.
- grid3d: new `semio-s-artifact-wfc-grid3d-fill` (🪣️fill). Same pattern.
- procedural 3d model: new `semio-s-artifact-procedural-3d-schema-descriptor` (🧬️schema/📜️descriptor) holds `generation3d_artifact_schema_descriptor` with its 20 include_str schema files; model re-exports it and drops the schema-registry dependency.
- Each: workspace members, `📜️script.ts` package lists, `📋️build-owners.json`, host Cargo.toml dependency. Expected after carve: bitmap ~3.4k, 3d ~3.2k, grid3d ~3.2k active lines; procedural about 16 files / 80 KB.
- TODO: compile each with `repo cargo ... check -p <pkg> --target wasm32-wasip2` one at a time, regenerate Cargo.lock of the bitmap, 3d, grid3d, procedural workspaces and dependents (wfc bridge, procedural bridge, hub), re-run `repo limits`.

## 2. Cargo.lock findings
False positive for the 98 nested bridge/oracle workspaces: `.gitignore` forbids committing `**/📦️packages/**/Cargo.lock`, the packages are tool/oracle workspaces outside Play components. Fixed the checker: policy key `lock.untracked` (`📦️packages`) in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🔣️.json`, honoured in `🔒️lock/🟦️.ts` and `🔒️lock/🦀️.rs`; new fixture case in `🧪️tests/🧫️fixtures/🔣️.json`. `repo limits` on a bridge manifest now reports nothing. The lock test run itself was not granted capacity.

## 3. Architect schema TS (hand-written, not generated)
`🔺️diff/🟦️.ts` and `📸️snapshot/🟦️.ts` split by domain into `🛡️guard`, `🧩️*-shared`, `🏗️*-program-structure`, `📐️*-requirements`, `🗂️*-records` siblings (each < 2200 lines); the originals are 27 and 13 line re-export hubs. Typecheck started, result not yet seen.

## Process note
Edits were made live before the staged-changeset requirement arrived; the carves should be completed to a consistent state (locks) before any further live changes.

## Update: locks and limits
- Hand-patched (no version moved) the new crate entries and host dependency edges into every lock that resolves a host crate: bitmap, 3d, grid3d, wfc bridge, procedural generation3d, procedural bridge, puzzle 2d/3d/5d, puzzle bridge, dev composition, dev fixture-sweep, hub. The procedural model lost its schema-registry edge, the descriptor gained it. The bitmap lock was written by cargo itself during the first check.
- Standalone compiles were stopped on request (host cannot support them); the bitmap fill check was killed by the memory warden before a verdict.
- `repo limits` on the touched manifests, crate folders, schema folders and a bridge manifest: 0 over, no lock finding. Near: bitmap-bitmap 3422/4000 lines, grid3d-editor 3215/4000 lines, procedural-generation3d 240169 bytes, architect program snapshot 228841 bytes (crate not touched by the TS split).
- Not verified: compilation of the four new crates, their tests, the lock test run, the architect TS typecheck.

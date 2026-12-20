# WFC Plugin Gate

`repo run @semio-tech/wfc-plugin:test --language=en` launched against a captured snapshot on 2026-12-20. Capture reported 3,137 changing files and retries bounded to the latest complete file. Gate has not yet returned a verdict.

The active WFC package exists at `✏️s/🔌️plugins/🀄️wfc`; an earlier inspection accidentally selected an archived ticket copy. No WFC source files were modified.

## Example Discovery

`repo examples list wfc --language=en` returns none although the five WFC artifacts contain 13 example units under `🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples` (4, 2, 2, 3, 2). The native repository `collect_example_roots` enumerates artifact-root examples and surface-root examples, not subset-root examples. Bitmap, grid3d, and wfc3d production text snapshot modules include the subset example assets directly. Discovery is not proof of runtime registration or execution.

All five artifact root Rust modules expose examples through public reexports from their schema or test-owner crates. Static mounting does not establish UI availability. Gate passed Cargo manifest and command import preflight and remains in `graph.host.plan` after 105 seconds; no test verdict. Snapshot digest `97aa381af104`.

Focused solver check `repo test-rust --language=en -- semio_s_plugin_wfc_engine::grid_job_drive_tests::wfc_job_drives_a_grid_2d_topology_to_a_valid_commit` selected one engine library test. It is waiting for Cargo lane disk room; no verdict. Broad graph slice awaits a 2048 MB capacity grant. Blocker `g1-m20-231` records graph delay.

## Grid and WFC3D Repairs

Grid2D TypeScript now preserves tile symmetry in snapshot decoding and diff replay, includes ChangeSolver and ChangeTileSymmetry in mutation union, and validates all before/after native JSON fixtures with Ajv. Grid3D JSON snapshot schema admits solver with the same constraints as ChangeSolver; Ajv tests cover missing and invalid settings. Grid2D 28/28 and Grid3D 20/20 pass via repo tools exec bun. Grid3D Rust snapshot currently lacks solver despite fixtures and existing solver mutation leaf: these results do not prove native parity.

WFC3D native aggregate, crate mirrors, target, text and compact original binary codec include ChangeSolver. Binary tag 20 appended, operation values are validated before conversion. Rust aggregate law includes solver round trip and fixture case. Native check is capacity queued; no compile verdict.

Grid3D native core now has solver enums, restart/settings validation and job mapping, snapshot field, aggregate leaf/builder/history wiring, roster test and schema protocol/grammar. Inference, restore and editor fill share the persisted settings. `repo limits` passed both 3D artifacts (0 over; 28 manifests). Native compiler and typecheck remain capacity queued, so no compilation or runtime result is claimed. WFC3D original operation uses typed solver scalar enums and validates settings before conversion.

Grid3D mutation aggregate JSON, GraphQL, protobuf and TypeScript, text grammar, binary protocol tag 17, mutation manifest, oracle catalog and feature rows now cover ChangeSolver. The independent Python oracle replays and inverts 18 of 18 vectors after correcting its fixture root. Ajv validates all 18 aggregate mutation payloads and snapshots (21/21 Grid3D tests). Grid2D 28/28. `repo typecheck` timed out after 300 seconds without a verdict. Native checks are queued for capacity; no compiled or runtime result is claimed. Scoped `git diff --check` passes.

## Final Handover

- Grid2D: snapshot JSON/TS, diff TS, mutation TS, fixture decoder and schema suite; Python independent mutation oracle now models solver and symmetry and finds its actual fixture folder. Focused TS suite 28/28 and Python replay/diff/outcome/inverse 18/18 pass.
- Grid3D: native snapshot solver and settings mapping; mutation aggregate, leaf mount, history target and native laws; inference, resume and editor fill consume persisted settings. Snapshot JSON and mutation JSON/TS/GraphQL/protobuf, mutation manifest, binary protocol, grammar, oracle catalog, feature rows and Python oracle updated. Focused Ajv suite 21/21 and Python replay/inverse 18/18 pass.
- WFC3D: aggregate mutation and builder, two crate mirrors, target, text grammar and native text and original binary receiving, tag 20, and aggregate fixture and codec laws now include ChangeSolver. Typed solver wire enums avoid allocating temporary strings. No native compile result yet.
- Native sessions: 57572 broad plugin graph waiting capacity, 59666 WFC engine test waiting memory, 70152 WFC3D mutation test waiting memory. Existing Grid2D typecheck MCP timed out after 300 seconds without a verdict. Do not infer a pass from any live handle. Repo limits across 3D artifacts reported zero over and four near; scoped git diff --check passed.
- Follow-up: Grid2D TS `patchedTile` should omit default symmetry when applying a patch to `none`, matching canonical native serialization; the Python inverse already does so. Grid3D dependency stamp and native receiving/copy accounting need actual runtime verification.

Grid2D native tile serializer omits `none` symmetry. TypeScript diff application now removes the property for that default, and the added fixture inverse test passes. Current Grid2D suite: 29/29; independent Python replay: 18/18. This resolves the prior TS follow-up.

## Native Engine Result

Run `20261220T020530494Z-45730-g72r5d` terminated exit 0. `grid_job_drive_tests::wfc_job_drives_a_grid_2d_topology_to_a_valid_commit` passed: 1 passed, 0 failed, 2 filtered, test time 0.19s. Cargo compile took 29m31s and emitted warnings. This validates only the selected engine test, not the plugin end-to-end.

## Native Gate Recheck

Prior broad plugin session 57572 (run `20261220T020154639Z-35697-sv3jyj`) and WFC3D roster session 70152 (`20261220T021345132Z-71986-sk5kd1`) ended 130 while queued and supply no test result. Current `repo limits ✏️s/🔌️plugins/🀄️wfc` found zero over limits across 76 manifests and 79 compile units, with 11 near. Full fleet broken report listed no checked WFC crates, so cannot establish current native plugin status. Static inspection finds bridge dependency paths and five artifact roots present and exports for standards/schema/editor/mutations, but is not a Rust typecheck. The new targeted WFC3D check was cancelled during generated-source preparation upon learning an existing WFC3D check was queued.

## WFC2D Native Fixture Gate

The artifact root mounts `solver_retunes_tests`, and its retune fixture defines `applies_to_committed_after`. Run `20261220T034454766Z-47105-q80l79`, session 14523, invokes that exact test from the WFC2D artifact workspace with a single Cargo job. Generated-source preparation completed; the run remains queued for host capacity. No compiler or test verdict is available.

## Graph Fill Publication Laws

The WFC2D `🔣️fill/🦀️.rs` and WFC3D `📑️fill/🦀️.rs` `drain_child` call `WfcJob::advance_one` headlessly; this interface does not return framework Preview/Commit outputs. The engine `⚙️engine/💼️job/🧩️job-struct-and-preview/🦀️.rs` `advance_one` returns `Collapsed` or `Discarded` for paintable events, `Worked` for non-output work, and terminal `Solved` or `Unsatisfiable`. The fill adapters batch visible flips up to 48 or the fuel bound, publish on nonzero `fresh`, and stage a terminal keyframe on completion; preparation separately publishes initialization ticks. A pulse can be meaningful even if the dense projection does not change, so the new laws observe both the actual pulse identity and a dense child singleton scan independently from the ledger. With fuel one they require each observed pulse/change to reach a decoded payload before a later one, check the trace includes its slot/tile/discard identity, require contiguous revisions and matching folded source projection, and require a terminal payload. These are native tests in each fill `🧪️tests/🔬️unit/🦀️.rs`; the hidden hooks record actual child pulses and read the child state. Their runtime result and compiler validity remain unverified due to capacity. The laws do not claim one payload per pulse when the host deliberately batches multiple units in a larger fuel span.

Scoped `git diff --check` passes. Four Rust formatting/parser requests were cancelled in the capacity queue without running; they provide no syntax verdict. The WFC2D Cargo fixture gate remains queued.

## Authored Example Fill Parity

The WFC2D fill terminal parity test now walks the shared `examples::documents()` roster (corridor, facade, hex-ring and terrain-ring); WFC3D walks corridor, facade and tower-stack snapshot builders. Each drives the editor fill to a done payload and compares assignments and contradiction with native inference, while requiring the retained SetSolve effect. These tests are written but not compiled or executed; the WFC2D Cargo run remains queued for capacity. The focused partial, burst and cancellation tests remain separately mounted.

## Test-Only Pulse Witness Wiring

Both graph fill source files gate witness fields, initialization, pulse capture and getters with `cfg(any(test, feature = "testkit"))`; normal runtime builds have no witness storage or update. WFC2D mirror `.../👁️preview/🧪️tests/🔬️unit/📦️packages/🦀️rust/Cargo.toml` enables the existing v1 `testkit` on its existing v1 dependency as a dev-dependency. WFC3D fill `.../📑️fill/📦️packages/🦀️rust/Cargo.toml` declares `testkit`; the editor package forwards it from its existing `testkit`; the WFC3D schema test mirror enables the editor dependency testkit in dev-dependencies. These add no package dependency or lock edge. Offline `cargo metadata --no-deps` via `repo tools exec --light` succeeded in both artifact workspaces and confirms both mirror feature requests and 3D forwarding declarations. Scoped `repo limits` passed, 0 over and 4 near; WFC2D v1 is 3907/4000 active lines. No native compile or test result is implied.

## Repo Reinstall Diagnostic

Historical captured run `20261220T045251744Z-50326-b5z1n7` reports native repo CLI install `E0433` (too many leading `super` keywords) but strips the source span. The current reinstall log no longer contains that diagnostic: its latest attempt ended exit 75 on capacity; the `hostAvailableOrFreeBytesV1` export failure earlier in that log is dated December 12. Current sampling source explicitly exports that name, and Bun named-import probe `20261220T045434156Z-55408-2ma2zc` succeeded. Read-only search of 771 cached Cargo fingerprint output files and recent repo run logs found no full E0433 source span. No exact live source defect or fix is established, and no duplicate build was started.

## MCP End-to-End Entry Route

`✏️s/🧑‍💻dev/📋️project.json` declares `mcp-client-e2e` as `repo:script`, uncached, with a dependency on `@semio-tech/framework-os-mcp-rs:build`. Its script entry `📜️script.ts` calls `receiveScriptProcessInvocation`, whose implementation rejects a missing actual parent process envelope; the separate root-opening `receiveOrOpenScriptProcessInvocationV1` is not used by this entry. `repo run --help` documents `--exclude-dependencies` as an owner-scoped target invocation that still receives an authentic envelope and bypasses graph-wide dependency resolution, but also explicitly omits declared prerequisite tasks. It is suitable only after the current prerequisite is independently verified; it cannot establish that the declared native server build ran in the same graph. The script itself still invokes `buildComponentClosureV1` for the specified model plugins and then runs both configured MCP servers. No supported graph-free route found that executes the target and its declared build dependency without a prior independent prerequisite; use the repaired canonical graph for complete declared execution. This is source and CLI-help inspection only; no build or end-to-end execution was started.

WFC2D session 14523 was polled again after a brief capacity-ledger running indication. Its actual stream continued `Waiting for capacity ledger` through 4,846 seconds, its run record remained running, and its persisted output still contained only `cargo waits for machine capacity`. There is no observed compiler start, retry, error or test verdict; the handle remains live.

## Paused Semantic Step

The host lends a semantic limit of the previously published `completed + 1`; it keeps a paused Step pending until an acknowledged preview advances that field. The five WFC fill adapters previously ignored that limit and batched up to 48 visible flips with `completed = decided`, which is non-monotonic on rollback. Each now counts a monotonic visible turn when one `advance_one` call produces at least one supported visible flip (or, for graph adapters, a resync changes the visible projection); with a semantic loan the burst stops once that count reaches the limit. Invisible preparation and search work can continue until there is publishable progress. Normal running still batches up to 48 visible flips. A terminal outcome may settle without a new visible turn. `completed` is now the visible-turn count with unknown total; existing counter indices 0 observations, 1 decided, 2 backtracks are retained, and index 3 `total` supplies open cells or slots. Host panel/browser work for accessible step and resolved/total presentation is owned separately.

The shared engine-oracle fixture `⚙️engine/🧿️oracle/🧫️semantic-step/🔣️.json` covers initialization pins, rollback, invisible work and the unrestricted 48-flip burst. The ticket `semantic-step-oracle.ts` validates it with Ajv and independently replays all four examples: 4/4 pass (run `20261220T053703173Z-51849-rbgscp`). The five existing fill unit suites now include a test using an actual original semantic work loan to demand the first one-turn preview and both counters. Those native tests have not compiled or run; the portable replay is a policy/vector check, not a native integration pass, and the fixture rollback case does not itself prove a live solver rollback. `repo limits` reported 0 over for the WFC plugin, and scoped `git diff --check` passed. Native WFC2D session 14523 remains capacity queued.

Correction to the earlier Graph Fill Publication Laws paragraph: `SearchPulse::Collapsed` is emitted at candidate selection, before domain removal produces a visible singleton. It is not necessarily a publishable event on that same turn. The pulse-immediacy witness and test-only pulse storage were removed; the graph law instead observes actual dense child projection changes independently and requires ordered matching publications. The semantic-step implementation counts actual supported drained visible flips and graph resync changes, not candidate-selection pulses. This remains unverified by native execution.

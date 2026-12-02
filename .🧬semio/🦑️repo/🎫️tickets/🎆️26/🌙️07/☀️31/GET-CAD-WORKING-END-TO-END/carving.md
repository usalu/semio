# 🪚️ Carving for the low-resource host (8 GB, one job, library ceiling 1,536 MB)

Date 2026-11-29, memory law in force (`admit.sh`, one cargo at a time, `-p` one crate). Source work first, measurement last; where admission kept waiting, the number is marked **unmeasured**.

## 1. The six units over the ceiling

| Unit (host library) | Before (measured, warden ledger) | Action taken | After |
|---|---|---|---|
| `semio_hub_cad` | 1,581 MB | Carved along the app fleet: the two `VcsArtifactApp` instantiations moved to `semio-hub-cad-editor-app` and `semio-hub-cad-viewer-app` (pattern of `semio-hub-process-*-app`); `CadApps` now wraps `CadEditorApps` / `CadViewerApps` with `From` impls, `plugin()` and the component entry are unchanged. Dropped four unused direct dependencies (`stdio-dwg`, `-obj`, `-step`, `-stl`: no `use`, only `cad-io` needs the sub-crates it names) which shrinks the closure of the hub final. | Both new crates `cargo check` clean (admitted, 5,120 MB grant, tree peak 1,606 MB and 2,978 MB with 3 jobs over the whole dependency graph). The lib peak of `semio-hub-cad` itself: see section 4, **unmeasured** unless a line there says otherwise. |
| `semio_s_artifact_stdio_binary_mutations` | 1,572 MB at ten threads, **1,331 MB at one thread (under the ceiling)** | Not carved; entry removed. 491 lines in total; the cost is the derive stack of `BinaryMutation` plus the editor `VcsArtifactApp` instantiation inside the same crate. The next step is one crate per instantiation (as for hub-cad), but the mounts carry `crate::standards::…` paths and need a re-export shim; blind edits would break the generated carve. | listed, unchanged (new host entry) |
| `semio_plugin_actor_input_decoder` | 1,552 MB (host entry 1,558 existed) | Not carvable by moves: the crate is one 9-line function. The peak is the monomorphisation of `OriginalJsonOutputSource<ActorInput>` (`receive_step` / `take_step`) for the derive-heavy `ActorInput`. Only a smaller `ActorInput` decoder instantiation (or putting the instantiation next to `ActorInput` in the owner crate) reduces it. | listed, unchanged |
| `semio_plugin_actor_input_wire` | 1,537 MB | Not carvable by moves: four files of 19 to 232 lines (`decode`, `empty-poll`, `lifecycle-ack`, `ordinary-open`). One crate per file is possible (each `-p` smaller) but 4 crates of one JSON-instantiation each is the same total; needs measuring per file. 1,537 is 0.1 % above the ceiling. | under the ceiling at one thread (section 4), entry removed |
| `semio_s_artifact_stdio_txt_tests` | 1,573 MB at ten threads, **1,381 MB at one thread (under the ceiling)** | Not carved; entry removed. A generated path-mount carve of the whole txt artifact (`🪞️mirror`), holding `TxtApps` with an editor and a viewer instantiation; it is also a *tests* crate that sits in the closure of release component finals (160 MB of bitcode in the hub-cad final, `carve-C3-final-memory.md`). Next: split `TxtApps` into editor and viewer app crates that depend on it (the enum cannot stay in the crate that owns the editor type). | not listed any more |
| `semio_os_flow_host_core` | 1,581 MB | Not carved. 98 lines at the root but the mounted modules are 1,487 lines (`✏️host-authoring`) and 1,386 lines (`🌳️host-evaluation-history`), all `use super::*` impl blocks of one `FlowHost` struct with `pub(in super)` fields: they need the host state split into its own crate first. | under the ceiling at one thread (section 4), entry removed |

The decoder and the wire are the finding that matters: a unit can be 9 lines long and still cost 1.5 GB because the cost sits in generic instantiation, not in source size. The ceiling law therefore has to be enforced by measurement, not by source line limits.

## 2. Linking

Findings (source and configuration, no measurement needed):

* The cad aggregate crate `semio-s-artifact-cad-cad` carried five `[[test]]` targets (pane smoke, transform tool, three panel suites) whose files live in the editor tree. Each target was its own executable and linked the aggregate closure (editor, io, inferences, mutations, model-diff) plus the editor fixture support: five links of the same closure.
* `semio-s-artifact-cad-cad-mutations` carried nine `[[test]]` targets (binary codec laws and eight create/delete model-slot fixture laws): nine links of the same closure.
* `semio-s-artifact-cad-cad-model` carried four.

Changes (moves only; test bodies unchanged, only the `mod context` mount of four files was lifted into one shared harness root):

| Crate | Targets before | After | Harness |
|---|---|---|---|
| `semio-s-artifact-cad-cad` | 5 | 0 | none (aggregate keeps its lib test) |
| `semio-s-artifact-cad-cad-editor` | 1 | 2 | `cad_editor_panes` = `🧪️tests/🪧️panes/🦀️.rs` (pane smoke, transform tool, panels inspection / artifact / catalogue, one shared `context`) |
| `semio-s-artifact-cad-cad-mutations` | 9 | 1 | `cad_mutation_laws` = `🧪️tests/🔭️integration/🦀️.rs` |
| `semio-s-artifact-cad-cad-model` | 4 | 1 | `cad_model_laws` = `🧪️tests/🔭️integration/🦀️.rs` |

Test executables declared by `[[test]]` in the cad plugin: **21 before, 6 after** (editor 2, mutations 1, model 1, model-diff 1, modes-edit 1, aggregate 0). Per-crate lib test executables are unchanged. Test names gain a module prefix (`pane_smoke::`, `cad_create_shape_model::`, …); the one tooling reference to a target name (`rust-package-commands/🟦️.ts`, `--test cad_model_laws -- cad_model_document_contract::`) is updated.

What did not move and why: the panel and pane tests construct `CadFixtureApp` through `CadPlayApp`, so they genuinely need the editor closure. They now link it once (in the editor crate, which they test) instead of five times through the aggregate. A narrow panel-only link needs the fixture support split into a panel view fixture (no app) and an app fixture: that is a test rewrite, not a move, and is left on the list.

Linker settings checked (source of the facts: `.cargo/config.toml`, `native-profile.toml`, `carve-C3-final-memory.md`):

| Setting | State | Effect on link memory |
|---|---|---|
| debug info | `debug = 0`, `strip = "symbols"` in `prototype`; the native runner sets `CARGO_PROFILE_{DEV,TEST}_DEBUG=0` | already minimal; a dsym or debug-info link is the usual 3 to 5x |
| dead strip | rustc passes `-dead_strip` on macOS and `--gc-sections` on ELF unless `-C link-dead-code`; not overridden anywhere | already on; verify in the link log with `--print link-args` before relying on it |
| linker | macOS: Apple `ld`; Linux gnu: `rust-lld` (config); a Linux or macOS lld run is the lever if ld64 is the 5 GB process (the probe records which process it is) | unmeasured |
| monomorphised copies | `-Z share-generics` is the default for opt-level 0, 1 and `s`, so upstream instantiations are reused, not duplicated | already on |
| panic strategy for tests | `libtest` needs unwinding; `panic = "abort"` is ignored for `cargo test`. `-Z panic-abort-tests` runs each test as a process and does not shrink the link | not available |
| executables per closure | the lever that worked: fewer targets (above); an `rlib` closure is linked once per executable, so N targets cost N times the closure | 21 to 6 in the cad plugin |

The hub final (`semio-hub-cad-component`, 300 MB wasm, 8,036 MB charged): measured 2026-11-24 (`carve-C3-final-memory.md`, 3 h 08 min thin LTO): the charge is the bitcode of the 953-library closure (6,259 MB) held from the start of thin LTO to the end; resident 2,198 MB, so the OS compresses the rest. The prototype profile (`native-profile.toml`: `opt-level = "s"`, `lto = "off"`, `codegen-units = 16`, `debug = 0`, `strip = "symbols"`, `debug-assertions`, `trim-paths = "object"`, back end serial for finals) does not run thin LTO, so the final is a link of the already compiled libraries and the 8 GB figure belongs to the `release-wasm` thin-LTO profile; the prototype final has not been measured under this law and was **not run** here (a component final under the memory law is a separate admitted ticket). What reduces it for both: a smaller closure. This change takes `semio_hub_cad` (272 MB of bitcode) out of one unit and drops four direct dependencies of the hub; the two tests-in-release items still open are `semio_s_artifact_stdio_txt_tests` (160 MB) and `dwg_snapshot_objects` (229 MB).

## 3. The ceiling law fails, not only reports

* `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/📜️script.ts`: `reportUnitCeilingV1` returns whether the unit raised the alarm; the wrapper now ends the compile with exit 1 (event `failed`, reason `ceiling`, nothing cached, bilingual alarm line on stderr) when an unlisted unit completes above the budget of its kind. Before, the line was written and the unit was cached and built.
* `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🟦️.ts`: the native build pass collects every ceiling alarm of its completed units and throws `Native build refused: N unit(s) above the compile-memory ceiling and not on the carving list` after the pass.
* The host warden already cancels an unlisted unit above its budget while it runs; the schema text of `unitCeiling` now states all three.
* Exceptions on the list with their measured peak: host entries added to `🎟️admission/🧬️schema/🔣️.json` for `semio_hub_cad` 1,581, `semio_plugin_actor_input_wire` 1,537, `semio_os_flow_host_core` 1,581 (all at ten threads, to be re-measured at one thread), `semio_hub_cad_editor_app` 1,674 and `semio_hub_cad_viewer_app` 1,574 (one thread); budget = measured plus at most 10 percent. The decoder host entry (1,558) existed. The `txt_tests` and `binary_mutations` entries I first added are removed (1,381 and 1,331 MB at one thread). The list has 82 entries (76 before).
* Run: `🧢️unit-ceiling` 13 pass and `🪓️ceiling-cancel` 3 pass (admitted); to rerun after the list edits. Not run: a unit-cache wrapper end-to-end run. Risk to read: units over the budget today that are neither on the list nor measured would now fail their build instead of printing a line; the warden was already killing them.

## 4. Measurements and state (HOLD in force since 20:05: no cargo, nothing more measured)

**Threads.** The first numbers (1,581 MB and the others of section 1) were taken with `-Z threads=0`; the coordinator pinned `rustc-bound` (one thread) afterwards. One admitted `cargo build -p <crate>` per unit through `rust-native.sh` (dev profile, resident MB per `--crate-name`, `🗑️generated/bound-*.txt`):

| Unit (host library) | Ten threads | One thread | Verdict |
|---|---|---|---|
| `semio_s_artifact_stdio_txt_tests` | 1,573 | 1,455 (seen building the hub-cad closure) and 1,381 | under 1,536, no carve, entry removed |
| `semio_s_artifact_stdio_binary_mutations` | 1,572 | 1,335 and 1,331 | under, no carve, entry removed |
| `semio_plugin_actor_input_decoder` | 1,552 | 1,241 | under in the dev profile; its older entry (1,558, ledger) is kept until the prototype profile is measured too |
| `semio_plugin_actor_input_wire` | 1,537 | 1,296 | under, entry removed |
| `semio_os_flow_host_core` | 1,581 | 636 | under, entry removed |
| `semio_hub_cad` (after the carve) | 1,581 | not measured: the build stops in `semio-framework-3d-brep-boolean-arrangement` (another agent's unfinished clip-endpoint-snap edit: `IntCurve`, `Curve2`, `closest_parameter` unresolved) | entry kept |

Caveat: the numbers are the `dev` profile of `rust-native.sh` (opt-level 0). The `prototype` profile compiles with opt-level `s`, which usually costs more compiler memory; the warden's own one-thread figures for the two hub app crates (1,674 and 1,574) are the ones to trust for those. No generics work was started for decoder, wire or flow_host_core: their peaks do not call for it. Dependency peaks seen at one thread while building: `pdf_model_graphics` 1,038, `semio_framework_kernel` 1,022, `artifact_flow_flow_model` 930.

The list has 80 entries: `semio_hub_cad`, the decoder host entry, and the editor-app and viewer-app entries are the host entries that stand.

**Admission tests (run, admitted):** `🧢️unit-ceiling` 13 pass, 0 fail; `🪓️ceiling-cancel` 3 pass, 0 fail (before the two list edits of this section; to be rerun).

**Ceiling law:** `unitCeiling.enforcement` is `report` (the coordinator asked that no other agent's build fails until every unit over the budget is listed with a bound-thread peak). Flip to `fail` then; the wrapper and the build pass already honour it.

**Compile checks run:** `cargo check` of `semio-hub-cad-editor-app` and `semio-hub-cad-viewer-app`: pass (tree peaks 1,606 and 2,978 MB over the whole dependency graph, ten threads).

**Not measured:** the `semio-hub-cad` lib after the carve, every link, the editor test suites below.

### The editor lib test (`semio_s_artifact_cad_cad_editor|host`, 6,089 and 7,039 MB, cancelled twice at one thread)

Split (source done, not compiled): the 118 tests that the lib test binary held (97 in the 11 modules of `mod unit`, 2 of `member-authority` included by the unit root, 18 of `import_and_progress`, 1 of `example`; counted by `async_test`/`#[test]` attributes in the worktree, including the two a6863e780f88f685a added) became four `[[test]]` targets of `semio-s-artifact-cad-cad-editor`:

| Target | Tests | Sources |
|---|---|---|
| `cad_editor_commands` | 35 | command-fixtures-and-retained-lanes 12, operations-and-file-effects 6, contributions 3, engagement-and-import 7, engagement-commit-and-render-probes 5, member-authority 1 + birth 1 |
| `cad_editor_import` | 25 | import-and-progress 18, geometry-media-and-owners 6, load-budget 1 |
| `cad_editor_history` | 26 | history-and-convergence 10, forest-mesh-and-schema 16 |
| `cad_editor_view` | 32 | view-model 16, rendered-scene-and-manifest 15, example 1 |

The lib has no test module any more; the `use` prelude of the old unit root is `🧪️tests/🧷️prelude/🦀️.rs` (included by every suite root); `typed` and `every_command` (shared by several suites) moved into `🧰️support`; the crate-private items the laws read are exported through `pub mod testing` (13 items raised from `pub(super)` to `pub`). Test names are unchanged inside their modules; the `--lib` filters of other agents become `--test cad_editor_*`. Targets are `[[test]]` targets of one package, not new packages: each is its own rustc unit and its own link, which is what the memory ceiling counts; new packages would add Cargo.lock and workspace churn for no memory gain. The first measurement (`first-suite.sh`, target `cad_editor_history`) was ended twice (exit 143 at 2,437 MB tree, then 130 when the HOLD file appeared); no peak for a carved suite exists yet. Decision for the grain after that number: if `cad_editor_history` (26 tests, the lightest fixtures) is above 2,500 MB, the cost is per test (async app state machines) and the suites split further, by module, one target each; if it is under, the other three stay as they are.

### The hub app crates (1,674 and 1,574 MB)

`semio-hub-cad-editor-app` and `-viewer-app` hold one `dyn_enum_close!` over one `VcsArtifactApp<EditorApp<CadPlayApp>, SemioMembers>` each: the cost is the instantiation of the `PluginApp` dispatch (every trait method delegated to the generic app) for the 3D editor, not source. Generics answers, in order of reach: (1) outline the non-generic core: a `PluginApp` method body that does not depend on the app type parameter belongs in a plain function the delegation calls (fewer monomorphised bodies); (2) the dyn boundary: one `Box<dyn PluginApp>` variant built by a factory in the editor crate removes the enum dispatch copy from the hub crate; (3) fewer instantiations: editor and viewer already share `SemioMembers`. Not started under the HOLD: each needs a compile to prove it.

## 5. Files changed

Source: `🌎️hub/Cargo.toml`, `🌎️hub/Cargo.lock`, `🌎️hub/🧩️compositions/📐️cad/{🦀️.rs,📦️packages/🦀️rust/Cargo.toml,🗃️apps/✏️cad-editor/**,🗃️apps/👁️cad-viewer/**}`; cad plugin `📦️packages/🦀️rust/Cargo.toml` of the aggregate, editor, mutations and model crates, the three harness files (`✏️editor/🧪️tests/🪧️panes/🦀️.rs` replaces `🪧️pane-smoke-target`, `🧬️mutations/🧪️tests/🔭️integration/🦀️.rs`, `🧬️schema/🧪️tests/🔭️integration/🦀️.rs`), the `mod context` mount removed from four test files, `🧪️tests/🔬️rust-package-commands/🟦️.ts`; the admission schema, the unit-cache wrapper and the component pass. Scripts of this ticket: `carving-chain.sh`, `link-chain.sh`, `link-probe.sh`.

## Current Wasm editor dispatch observation

The active `semio_hub_cad_editor_app|wasm32-wasip2` compiler was reported at 1,550 MiB while still running, 14 MiB above the 1,536 MiB library ceiling. This is an in-flight sample, not the final peak or evidence that the unit failed. The current native-build admission schema (`🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧬️schema/🔣️.json:87–92,635–640`) lists this crate only for `host` (1,674 MiB observed, 1,842 MiB budget), not `wasm32-wasip2`; the host exception does not cover this Wasm unit. The unit-ceiling law treats an unlisted target over 1,536 as exceeded (`.../🧪️tests/🧢️unit-ceiling/🟦️.ts:114–116,144–146`). This is a genuine clean-build and small-host admission risk, but not proof that the current live build will be killed: recorded warden policy distinguishes reporting from a danger-time stop, and host availability and final peak remain unknown.

The current editor package (`🌎️hub/🧩️compositions/📐️cad/🗃️apps/✏️cad-editor/🦀️.rs`, `📦️packages/🦀️rust/Cargo.toml`) already isolates editor from viewer; its body contains one concrete `VcsArtifactApp<EditorApp<CadPlayApp>, SemioMembers>` and a one-variant `dyn_enum_close!`. There is no remaining independent second app instantiation to split from that unit. The prior 1,674 MiB host sample and the one-variant generic-dispatch analysis above support investigating a narrower boundary inside the generic framework implementation, not inventing a second CAD app or moving this thin enum unchanged. The smallest domain-aligned candidate is to identify a large `PluginApp` lifecycle body whose implementation is actually independent of the app type and outline it into its existing framework/domain owner behind a non-generic interface; keep concrete type-specific behavior at the call site. A dynamic boundary may reduce downstream duplicate dispatch but is not evidence that the editor unit's own monomorphization shrinks. Neither change is yet measured or proven to get below 1,536; profile the completed unit's real peak and relevant monomorphizations, then verify rebuilt Wasm and behavior under the existing target-specific ceiling. No compiler was interrupted or started for this audit.

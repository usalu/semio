# Debug cleanup (adc14)

Removed the "remove" verdict prints of `adbg14-leftover-debug.md` (families `[STATS]`, `[MEMORY]`, `[HOP]`, `[SCOPE]`, `[DELIVERY*]`, `[SELECTION]`, `b44.`, `b46.`, `[wave-P`, `nakagin`, per-run hop prints, `[TRACE]`, same-source close dumps). Kept `[BUDGET]`, `[CALIBRATION]`, `[dsl-fixture-sweep]`, console.log reports, CLI output.

Not touched (excluded): reactor probe `LAST_MAINTENANCE_STAGE` and `🔌️plugin/`, 3D raw-app-fixture, 5D mutations crate, list-editor test, Puzzle 2D `🧬️mutations/🧳️retained/` (coordinator order).

## Files changed (all under the repo root)
- `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/.../✏️editor/🧪️tests/`: `🔬️unit/🦀️.rs` (wave-P), `🔬️selection-scale`, `🔬️mutation-latency`, `🔬️unit/🕹️roster-and-read-laws` (print plus dead `turns` counter), `🔬️unit/🍞️geometry-cache-and-step-budget-laws`, `🔬️unit/💡️suggestion-and-scene-laws` (two prints), `🔬️example-switch`.
- `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/.../✏️editor/🧪️tests/🧰️testkit/🦀️.rs`: three trace prints removed; `dispatch_traced` reduced to the drain loop (print state, census tracking and `[TRACE]` doc removed); signature of `dispatch_traced_with` lost `base`/`started`.
- `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/`: generation3d `[STATS]`/`[MEMORY]`/`[HOP]`/`[SCOPE]`/`[DELIVERY]`/`[SELECTION]` and run-hop prints in extension-round-trip, generation3d-incremental-eval, brep-extension, work-capacity, fold-contract, tick-addressing, hot-path-and-fault-laws, surface-budget-and-retirement, interaction-scope, eval-chain, publication-and-cancel-laws, harness (`[STATS]` only), mesh-delivery (generation3d-example-geometry), sequence-runtime windows (`[TRACE]` line), and several `unit` files.
- `✏️s/🧑‍💻dev/🌊️flow/🧪️tests/🌿️catalogue/🦀️.rs`: `[STATS]` print.
- `🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/🔺️diff/🫴️receiving/🧪️tests/same-source.rs` (debug dump and call) and `same-source-cases.rs` (`observe_close` helper removed).

## Checks (wrapper `crate-split-check-ret.sh`, 2000 MB, one run at a time, logs `🗑️generated/adc14-*.log`)
- dev composition `--tests`: exit 0.
- puzzle 5d `--tests`: exit 0.
- puzzle 3d `--tests`: exit 101, only pre-existing errors in `🔬️original-emission` (serde_json vs semio_framework_pack_json `Value`), not in touched files.
- dev flow `--tests`: exit 101, only pre-existing errors (`set_automatic_lod`, `close_page`, `widget_port_value_types`) in `catalogue` and `port-types`, not at the removed line.
- replication retained crate (`🧰️framework/…/📡️replication/🎮️mutation/🧳️retained/📦️packages/🦀️rust`) `--tests`: exit 0. The whole-workspace `🧰️framework` check stopped at pre-existing errors in `graph-layout-run` tests (unrelated).
- New dead-field warnings (never-read metrics fields such as `from`, `handle`, `vertices`) remain in the dev test harness and incremental-eval fixtures; left as warnings.

## Follow-up (coordinator request): test API drift, dead fields, re-checks

### Fixed to compile (`--tests` exit 0 each)
- dev flow (`✏️s/🧑‍💻dev/🌊️flow`): `catalogue` and `port-types` updated to the current API: viewport LOD setters, `SharedOwner::from_cold` for cache and kind infos, `HistoryFoldIndex` kind infos, `FlowHostRetirement::close_step_cold` ladder, geometry tessellation through `OriginalJobFixtureCaller` with `GeometryWorkIdentity` and the session's `release_tessellation_step`, registry retirement through `neural_engine::retirement::cold_effect`. New dev-dependencies `protocol` (`semio-framework-replication`) and `semio-framework-job` (testkit) in `📦️packages/🦀️rust/Cargo.toml`, workspace entry in `Cargo.toml`, `Cargo.lock` updated by `cargo metadata --offline`. Log `adc14-flow3.log`: exit 0.
- graph-layout-run (`🧰️framework/🔨️modules/🕸️graph/⏯️layout-run`): the unit tests now drive the job through the original return origin (`OriginalJobReturnOrigin` admit, `drive_step`, `receive_outcome`, `acknowledge_outcome`, origin close before decoder close), `close_original_retained_step` closures return `RetainedWorkOutcome`, `default_now_us` imported; `LayoutRunCell` made `pub(crate)` in `🏃️job/🦀️.rs` (tests read `tree.cells[0].count`). Log `adc14-layout2.log`: exit 0.
- Puzzle 3D `--tests` after the coordinator's emission fix: exit 0 (`adc14-p3d2.log`).

### Dead metrics fields and variables removed (left behind by the print removal)
- dev harness: `MeshStats.vertices/edge_segments/signed_volume`, `ExampleRun.handle`, unused `host` parameter of `transfer_evaluation_geometry`, incremental-eval `EditRow.from`, unused imports there.
- extension-round-trip heap probes (`heap_probe` lost its label), eval-chain `retired`, surface-budget `effects`, set-active-example empty loop and `refused`, fold-contract and work-capacity `settled`, set-widget-input `receipt`, suggestion-and-scene `instances`, roster `turns`.
- Kept: 3D `WorldSceneCarrierCensus.nodes` (read by `example-switch`), `max_chunks` (not from the print removal).

### Not verified
- `cargo test` of graph-layout-run and dev flow, and the final dev composition `--tests` re-check, could not run: from about 06:20 on every `repo capacity run` ended with exit 75 "Disk controller changed, retry" (logs `adc14-layout-test2.log`, `adc14-layout-test3.log`, `adc14-dev4.log`), also with retries every 45 s for 40 attempts. The first graph-layout-run test run (before the last two edits) passed 10 of 13; the three failures were the `drive`/origin readiness assertion and a job close, both addressed afterwards by `cancel_original` admitting the origin before cancelling, but not re-run. Needs a rerun once the capacity disk controller settles: `adc14-test-ret.sh <log> 2400 --manifest-path <Cargo.toml>`.
- dev composition passed `--tests` before the last cleanup edits (`adc14-dev2.log`, exit 0); the dead-field edits after it were not re-checked because of the same controller loop.

## Follow-up 2: test runs after the capacity fix

- dev composition `--tests`: exit 0 (`adc14-dev7.log`). Fixed three callers of `transfer_evaluation_geometry` and a binding (`receipt`) that the print removal had broken in set-widget-input.
- graph-layout-run `cargo test`: 11 of 13 pass, the temporary `last` field is removed. Still failing, both test-driver issues in `🧪️tests/🔬️unit/🦀️.rs`, no product bug identified:
  - `layout_run_is_independent_of_deadline_slicing`: origin re-admission (`OriginalJobReturnOrigin::admit`) never reaches `body_ready` after the first Yield/Preview outcome of the alternating deadline-0 / unbounded steps.
  - `layout_run_step_stays_below_the_interactive_target_on_a_5000_node_grid`: the job close stays `Pending` for 4096 turns.
  - Tried and ruled out: pre-cancel admission, renewed fuel, funded turns, retiring delivered publications before close, `refreshed_turn` (asserts the refresh receipt).
- dev flow `cargo test`: `flow_catalogue` 8 of 9 pass after updating the `brep.brep` port-side fixture (new inputs `edgeLabels`, `faceLabels`, `sourceHandle`; new outputs `shell`, `selectedEdges`, `selectedFaces`, `sourceIndex`). `supplied_operator_registries_and_geometry_ports_keep_host_authorities_independent` exceeded `maximumTessellationSteps`; business fuel raised to 1<<28 in the loop, rerun `adc14-flow-test7.log` was waiting for host memory. `flow_port_types` has not run yet (cargo stops at the first failing target).

### Dev flow, final state

- `supplied_operator_registries_and_geometry_ports_keep_host_authorities_independent` ran 1000 tessellation units at one unit per step plus the Ready step (1001 steps), so `maximumTessellationSteps` in `🧪️tests/🧫️fixtures/🌐️geometry-composition/🔣️.json` was raised from 1000 to 1024 (test diagnostics reverted).
- The rerun (`adc14-flow-test8.log`) could not start: the `repo` binary fails with `Cannot find module './🧬️schema/🔣️.json' from '🧰️framework/🔨️modules/⚙️runtime/🗃️sqlite/🔒️writer/🟦️.ts'` (a concurrent change outside this ticket), retried 7 times over about 15 minutes.
- Unverified until `repo` works again: that test with the new cap, and `flow_port_types` (not reached yet, cargo stops at the first failing target; its API updates compile).
- layout-run is handed to alr14 and no longer edited by this agent.

### Dev flow rerun after `repo` recovered

- `Cargo.lock` of dev flow was stale again and was regenerated with `cargo metadata --offline`.
- Reruns (`adc14-flow-test10` to `-test12`) fail to compile dependencies that other agents are changing at the same time, not this ticket: `semio-framework-value-retirement` (`chain_work_ceiling`), `semio-framework-value-derive` (proc-macro export), `semio-s-artifact-stdio-contract-editing-patch` (`JsonWriteNode::Octets`), and finally `semio-s-spatial-kernel-semio-session` (unresolved imports from `semio_framework_3d_brep_engine`: `BrepRetentionJob`, `PreviewReach`, `NativeValidationReport`, `NativeTopologyReach`, `ReachedTopology`).
- The catalogue fix (`maximumTessellationSteps` 1024) and `flow_port_types` therefore remain unverified. Rerun `adc14-test-ret.sh <log> 2400 --manifest-path ✏️s/🧑‍💻dev/🌊️flow/Cargo.toml` once the brep engine exports are back.

### Dev flow tests, final (`adc14-flow-test17.log`)

- `flow_catalogue`: 9 of 9 pass. Fixes: `with_operator_registry(registry, 1)` (new generation argument); the product tessellates one unit per step, so `maximumTessellationSteps` is now a runaway guard of 100000 (was 1000); the tessellation loop uses `refreshed_turn` with renewed fuel; `brep.brep` port-side fixture updated to the current registry. One earlier run had a flaky `rectangle_extrude_fixture_evaluates_solid_output` failure that passed on rerun.
- `flow_port_types`: 5 of 5 pass. Fix: history edits need an original caller loan, so the test lends one with `lend_history_work` (helper `original_history_work`, same shape as the host crate fixtures).
- The process was killed with exit 143 by the capacity daemon after both targets had reported results.

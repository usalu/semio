# semio-plugin-tests-10: compiles, 28/30 pass (2026-11-28)

Plain cargo `-j 2`, target `/Users/ueli/t/src-pt9` (deleted), `RUST_MIN_STACK=128M`, each test run alone from the manifest dir (`pt9-each.sh`, `pt9-build.sh`, `pt9-digest.py`, `pt9-err.py` in the ticket folder). 211 compile errors -> 0. Builds paused while a wasm32-wasip2 build ran, as requested.
Paths relative to `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/`.

## Result
28 pass, 2 fail (both in `🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-2/🦀️.rs`):
- `retained_child_group_publishes_one_acknowledged_parent_child_gesture_and_retires`
- `typed_ladder_never_hands_a_guest_interaction_verb_to_the_host_on_any_turn`

## Open (diagnosis)
Both drove a typed command with `dispatch_original_fixture_command` (action route). The product now answers "action 'compositeEdit' is not a framework-reserved action": typed commands go through `VcsArtifactApp::drive_typed` (typed ingress). The tests now admit through a local `admit_typed_command` (ingress, renewed fixture turns, maintenance, paid source close) and get past admission (operation runnable and pending). Then:
- retained child group: the runtime live cleanup faults at turn 0 ("original cancellation node retains a shared alias"): the cancellation issuer born by the fixture caller (`ensure_fixture_cancellation_issuer`) is still aliased when the runtime's own pump takes the app. The test moves the app into a `PluginRuntime` after admission; that hand-over needs the fixture issuer retired or the whole flow driven by the runtime.
- typed ladder: after admission no result page is ever published (30 s, 193k turns, lanes empty); the per-turn `advance_typed_operation_publication` under the test's loan makes no progress and a result page reaches Drop unclosed. Needs the same issuer/source ownership decision as above (mounts host `🪝️mounts/👥️wp3-owners/🧪️test-hosts/🧵️retained-command/🦀️.rs` is the working template).
`dispatch_original_fixture_command` in `🧪️testing/🧪️artifact-app-laws/🎟️fixture-dispatch-steps-and-document-loading/🦀️.rs` is stale for every typed command and should be rewritten on `drive_typed` (shared crate, left untouched; other crates using it will hit the same refusal).

## Product changes (test seams and one real fix)
- REAL FIX, reaches sourcing wasm (behaviour only on a refused retirement-factory turn): `📜️declaration/📨️emission/🛬️lifted/📦️preparation/🦀️.rs` `retire_one` now records the factory turn's work in `last_work` when the factory refuses (it was lost: `last_turn_work()` read 0 after a refused admission). Covered by `child_emission_factory_admission_refusal_restores_the_exact_input_for_the_same_provider` (work 94).
- Test seams only (feature `cleanup-probes` / `artifact-app-testing`, off in wasm; the wasm32 cfg of `maintenance_probe_entries` is unchanged): `⚛️reactor/🏃️runtime/📥️staging/♻️reactor-lifecycle/🧯️cleanup-pumps/🦀️.rs` (probe entries counter, `RUNTIME_CLOSE_CONSTRUCTION_LIVE/FAIL` and `original_allocation` widened from `cfg(test)`), `🛎️app-cell/🦀️.rs` (`maintenance_probe_entries`), `🧵️instance/👷️jobs/📥️staging/🧾️typed-operations/🦀️.rs` (`typed_operation_result_state_for_test`).

## Test and crate changes
- `🧷️companions/🍈️tests-10/📦️packages/🦀️rust/Cargo.toml`: depends on `semio-plugin-tests-05-4` (support_1 moved there in the concurrent tests-05 split; I did not touch tests-05*), new deps `semio-plugin-store-lifecycle`, `semio-framework-actor`, `semio-framework-value` feature `testkit`, lifecycle feature `cleanup-probes`.
- `🕹️interaction/📡️live/📨️dispatch/🧪️tests/📨️dispatch/🦀️.rs` (15/16 dispatch laws now pass): explicit imports instead of `use super::super::*`; session admission renews the fixture turn per step (`renew_fixture_turn` = `fixture_renew_turn` + `renew_payload_page_grant`, the host's per-turn birth service); `run_ingress` drives `plugin_exchange` with a persistent `OriginalCommandExchangeState` until `applied` and closes the decoded owner as the reactor does; interaction store slot swap via `OriginalStoreSlot`; contended-pump law steps and closes under `with_original_native_weak_parent`.
- `🧪️tests/🧩️composition/📨️emission/🦀️.rs`: effect-based preparation (`in_effect`, `observed_in!`), new `ErasedSnapshotRetirement`/`ArtifactOwnedValueRetirementFactory` fixtures on `factory_retire_framed`, quoted close grants for the owned batch, birth accounting compared net (`requested - released`, the transient label string is freed during birth).
- `🕹️interaction/📃️query/🧪️tests/🧰️original-owners/🦀️.rs`: `admit_constructor` through `semio_framework_value::testing::fx` (shared with the interaction query tests, which are separately stale).
- part-2: `plugin_step_*_cleanup(runtime, cx)`, `receive_native_result_pages` (copied `NativeResultWire`), `handle_action` signature, `child_composition.children`, `stores.store`, owner set on the registered child.

Not in scope and observed stale: part-3 (`native_pages` undefined, `new_bare_test_child`), interaction query tests, `🧩️composition/📨️emission/📦️preparation/🎟️receipt/🧪️tests`.

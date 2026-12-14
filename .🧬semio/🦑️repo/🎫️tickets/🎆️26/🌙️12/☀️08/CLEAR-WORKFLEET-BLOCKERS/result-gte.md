# Lane GTE result (12/12 ~04:15)

## Done
- generation3d `check --keep-going --workspace --tests`: ~114 test-code errors fixed, last run exit 0 (c6, 12/12 ~02:45).
- Missing testkit crate: NOT lost or renamed. `semio-s-artifact-procedural-3d-testkit` exists and is declared; the lib `#[cfg(test)]` in `🚪️io/💾️binary/🧬️mutations` duplicated types through the testkit -> mutations dev-dependency cycle. The testkit-based round-trip test moved to the integration target `mutation-laws` (`🧬️schema/🧬️mutations/🧪️tests/🔬️unit`, now `binary_document_text_round_trip_with_operation_applied`, passes).
- Buckets (root API change -> fix):
  - `close_step(grant)` / `close_original_retained_step` -> `close_original_effect_step(cx,demand,|effect|x.step(body,effect))` (flow-source host-scratch, scene, generation fold, projection, rows, flow-overlay).
  - `advance`/`take_*` now take `&mut RetainedAllocationEffect` -> shared helpers `observed_in/observed_effect/settled/effected` added once to `🫀️foundation/🌊️flow-source/🧪️caller/🦀️.rs`.
  - Shared-lease admission -> `reads::admit_arc_lease`, `arc_lease_admission_demand`, `artifact_retirement_box_close_step`, `snapshot_registry_alias_close_step`, `into_failure()`; scene test denied take uses `with_original_source_effect`.
  - Source admission staged machine + projection retain -> projection laws rewritten with `funded_turn`/`funded_source_turn` + `RetainedOwnedProjectionAdmission` admit/take.
  - `start_original` -> `OriginalFixedOutputJob::admit` (dual-trait problem in the compute lib test module).
  - `WidgetInputs::new_cold` takes an iterator (3 call sites).
  - sqlite snapshot tests -> `original_owners::{encode_native,decode_native,export_sqlite,import_sqlite}` (OriginalSnapshotRefusal `.0`); io-sqlite 13/13 pass.
  - `Arc<WidgetEvaluation>` -> `SharedEvaluation` in geometry unit + original-field tests.
  - panels: `collection_input` gained `highlighted`, `infos.get().get(kind)`; 24 tests now open `UiArenaFixture` (new dev-dep `semio-ui-contract-values` testkit).
  - mounted-registry source scan reads the host owner catalogue files (moved from the mutations lib); `semio_plugin` dev-dep added to editor-unit-tests.
  - `Generation3dMutation` drop needs `retire_cold`: `Retired` guard added to the 8 kind-fixture files (create/delete-generation, drag/rotate/scale, change-widget-input).

## Verified-by
- `repo cargo ... check --keep-going --workspace --tests` on generation3d: exit 0.
- `repo cargo ... test` (RUST_MIN_STACK=32 MiB): io-sqlite 13/13, mutation-laws `binary_document_text_round_trip_with_operation_applied` ok, widget/synapse/document kinds ok.

## Not done / not run
- Runtime failures that remain after compile (first test run t1, before the arena/guard/scene fixes; re-run t3 pending): geometry lib 18 failed (two tests spin >10 min: `geometry_compute_context_injection_controls_actual_inference`, `inference_reads_the_explicit_admitted_catalogue`), set-widget-input 8 ("mesh original parser/projection receipt exceeds caller grant", number fixture drift), transforms 5, generation3d editor-routes 16 / mutation-laws 6 / io-round-trip 3 / action-producer 2 / pane-smoke 1, mutations lib 2.
- Fixes for the arena fixture, `Retired` guards, scene `with_original_source_effect` and projection `funded_source_turn` were written after t1 and are only compile-checked if the later test run reports it (see coordination line).
- Last verification attempts (t3 test run, c7 check of mutations + retained-source-laws) were NOT conclusive: geometry lib refused by the capacity ledger after 800 s, then `No space left on device (os error 28)` on `.cache/b/r/m/u`, and a framework edit by a peer (`semio-framework-value` `admit_from`, `crate::RetainedCloneProgress` qualification) broke the `set-widget-input` lib compile. So the Retired guards, UiArenaFixture inserts, scene `with_original_source_effect`, projection `funded_source_turn` and mounted-registry source scan are WRITTEN, not run (the last full `--workspace --tests` check c6 predates only the guards/arena/scene/projection-source edits; those were made after c6 started or after it: arena inserts, Retired guards, scene source effect, projection funded_source_turn, mounted-registry scan).
- Retry: `repo cargo --store=shared --configuration=prototype -- test --no-fail-fast -p semio-s-artifact-procedural-3d-{mutations,editor-panels,editor-unit-tests,retained-source-laws,set-widget-input,transforms,geometry}` with `RUST_MIN_STACK=33554432` once disk space and the peer framework edit settle; skip the two spinning geometry tests while diagnosing.
- 12/12 later: coordinator cleared lane p9979c6; reruns (t4 six crates, r1 retained-source-laws alone) were then refused by the capacity queue (admission grant growth cancelled after 683 s) and finally died with `No space left on device` on the shared build partition `.cache/b/r/m` (/dev/disk19s1, 72 GiB, 100 percent, 32 MiB free). Runtime-failure triage (spinning geometry tests first, then geometry 18, editor-routes 16, set-widget-input 8, mutation-laws 6, transforms 5, io-round-trip 3, action-producer 2, mutations 2, pane-smoke 1) is NOT started: no compiled test binary is available to me until that partition is pruned. No peer framework edit broke a compile in the last attempt (the only failure was disk).

## Update (resume after disk reclaim)
- Spinning geometry tests: sampled live; both spin in `EngineFixture::step` loop (`engine.step(1)` repeated never reaching `done`; engine never completes with fuel 1). Test loops now bounded (100000 iterations with an assertion) so they fail fast instead of spinning; root cause (engine not completing at fuel 1 under the new work-loan contract) still to diagnose.
- Geometry lib run g2 blocked by peer edit: `semio-s-spatial-kernel-semio-session` no longer compiles (brep_engine exports removed). Not mine; named in coordination.md. Remaining runtime failures not yet run (written, not run).

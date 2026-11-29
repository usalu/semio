# Cancelled whole-document load: live cleanup faults with "schema close changed Source or Work"

## Symptom
Browser scenario `process-cancel-load.json` (report `🗑️generated/d2000-cancel-load-report.json`, log `d2000-cancel-load-live.txt`): about 2 s after the Concrete Forest pick the shell cancels the load. The log then shows, in this order: `[actor] original-turn.semantic plugin.internal.prior-outcome: runtime live cleanup faulted for instance 1 ... (last reading: prior outcome ended: schema close changed Source or Work; last progressing owner: host-crossing)`, input #3 `historyEditCancelReplay refused: dispatch-failed`, `shell.documentTransfer.load-failed`, `typed-operation completion effects failed ... native-return-refused: authority (invariant-violated)`, `role switch to viewer failed`, later `undo refused`. The instance stays poisoned (every later turn replays the stored prior-outcome fault, see `cancel-replay-cleanup.md`).

## Where it is raised
`close_dispatch` of the schema record matcher (`🧰️framework/🔨️modules/🌱️value/🛬️decode/🧳️owned/🧩️record/🔎️schema/🦀️.rs`) refuses with InvariantViolated `schema close changed Source or Work` when the effect's invocation has no Source turn, or a different one than the effect's Work (`invocation.source_turn().is_none() || != effect.work_source_turn()`). The check is correct: a resident schema matcher (a record decode that was in flight when the load was cancelled) may only close inside an effect whose Work carries the resident Source's own turn.

## Root cause
`record-open-phase.md` had already shown this at unit level: closing an in-flight member snapshot open after a cancel in the middle of Receive failed because the close ran in a plain `cx.with_original_effect(..)` (`with_original_effect_at(None, ..)`), which carries no Source turn. That was fixed for the open's own `Phase::CloseReceiving` (`closed_on_source`). Every other close path of the same in-flight owners still used the plain effect:
- the lifecycle close helpers `plugin_effect_idle` / `plugin_effect_close` / `plugin_controlled_effect_close` (`plugin/🏛️ownership/⚠️failure/🦀️.rs`), through which the cancelled load's cleanup closes its archive-load, replacement and member owners (retained `active` snapshot opens, hydration, entries), and
- `InitialMemberStoreOpen` itself (`store/🧩️composition/🚪️open/🏭️operation/🦀️.rs`): `close_step` (-> `close_owned_field`: `active`, `hydration`, `member`) and `drive_active_hydration_retirement`.
So the cancelled load's cleanup job ended in `Fault(PriorOutcome)` as soon as the close reached a retained schema matcher, and the instance was poisoned.

The placement authority change in `♻️cancellation/🎟️issuer/🦀️.rs` (`placement-authority.md`) does not interact: it only concerns keyed lease admission, and the log shows no `native-return-refused` before the schema close fault.

## Fix
- `plugin_close_effect` (new, `plugin/🏛️ownership/⚠️failure/🦀️.rs`): opens the close effect with the resident Source's own turn (`with_original_source_effect`) when the context has one, else the plain effect. `plugin_effect_idle` (hence `plugin_effect_close`) and `plugin_controlled_effect_close` use it. A producer whose Source is absent is still accepted (the check is `producer.source.is_some() && != work.source`), so no close that worked before can fail.
- `with_close_effect` (new, `store/.../🏭️operation/🦀️.rs`): same selection for `InitialMemberStoreOpen::close_step` and `drive_active_hydration_retirement`.
No compatibility layer; birth and construction effects keep the plain effect (their proofs require equality with the construction's own Source).

## Laws
- `a_lifecycle_close_effect_carries_the_resident_source_turn` (`plugin/🏛️ownership/⚠️failure/🧪️tests/🦀️.rs`, crate `semio-plugin-ownership`): inside a fixture Source turn, the effect of `plugin_effect_close` (the route of `plugin_effect_idle`) reports `work_source_turn() == cx.original_source_turn_identity()`.
- `a_typed_operation_right_after_a_cancelled_replay_succeeds_before_the_load_retires` (`plugin/🧪️tests/🧪️folder-reload-route`, crate `semio-plugin-tests-07-3`): the browser order. The existing cancel law is now `scan_cancelled_replays(false)`; the new law is `scan_cancelled_replays(true)`, which runs a typed action (`undo`, the turn a role switch rides) straight after the cancel, before any live-cleanup turn paid for the load, and then requires: no live-cleanup turn refused, `maintenance_status` not a Fault, the load retires Cancelled over the previous document, a further edit and undo accepted, the instance retires through its close ladder. Limit: the toy program has no record members, so it cannot hold a resident schema matcher; the matcher close itself is covered by the unit laws (`genuine_original_drawing_member_receives_closes_and_funds_exact_handoff`, member-open-store) and by the helper law above. A role switch exists only in the real apps and is covered by the browser scenario.

## Changed files (under `🧰️framework/🛍️products/💻️os/🔨️modules/`)
- `🔌️plugin/🏛️ownership/⚠️failure/🦀️.rs`
- `🔌️plugin/🏛️ownership/⚠️failure/🧪️tests/🦀️.rs`
- `🏪️store/🧩️composition/🚪️open/🏭️operation/🦀️.rs`
- `🔌️plugin/🧪️tests/🧪️folder-reload-route/🦀️.rs`
- ticket: `cancel-load-cleanup.md`, `cancel-load-cleanup-run.sh`, `🗑️generated/rebuild-request-cancel.txt`

Hub rebuild needed (Rust defect): see `🗑️generated/rebuild-request-cancel.txt`.

## Evidence
- `semio-plugin-ownership --lib a_lifecycle_close_effect_carries_the_resident_source_turn`: ok (1 passed). The first attempt also covered `plugin_controlled_effect_close`, which needs a native decoder; that half was dropped from the law (it shares `plugin_close_effect`).
- `semio-os-store-member-open-store --lib`: 4 of 4 ok with the `with_close_effect` change (includes `genuine_original_drawing_member_receives_closes_and_funds_exact_handoff`).
- `semio-plugin-tests-07-3` (`-- a_cancel a_typed_operation`): 5 of 5 ok, including `a_cancelled_replay_leaves_the_runtime_instance_live_and_accepting_actions`, `a_typed_operation_right_after_a_cancelled_replay_succeeds_before_the_load_retires`, the receipt law and the cancel-at-any-point law (19.6 s; the new test code compiles).
- No browser re-run: hub not rebuilt (see rebuild request). The root cause is inferred from `record-open-phase.md` and the code path, not observed in the browser; the cancelled-cleanup fault class is the same as there.

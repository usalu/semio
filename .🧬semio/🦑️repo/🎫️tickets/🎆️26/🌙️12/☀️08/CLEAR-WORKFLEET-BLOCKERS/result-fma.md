# Lane FMA result (12/12 ~00:40)

## Done
- Removed the stray `DBGP closing=` eprintln in `value`-job `🎟️origin/🦀️.rs` (grep: 0 hits).
- Generic bounded chaining (128 paid units per advance; stops on cancel, yield, no progress) in the typed ingress, `🧷️command-routes/📥️staging/🚦️actions/🦀️.rs`:
  - `prepare_original_action_source` now loops `prepare_original_action_source_unit` (argument selection, production, wire admission ladder, `typed-source#wire-catalog-record-pending`).
  - `drive_original_typed_command` loops `dispatch_typed_command_inner` up to the handoff only (stops once `receipt` is set: receipt construction and final handoff keep their own turns). A first version that also chained the receipt phase made every edit never settle (4097 turns, close owner Begin); fixed.
- Re-landed from audit-lost-work (admission/typed-ingress scope): `drive_runtime_typed_command` 128-unit chain (`🏃️runtime-command/🦀️.rs`, same receipt stop; `make` made reusable via Option) and `handle_command` / `handle_command_frame` bounded chain around route capture + dispatch (`🔌️plugin-app-impl/🦀️.rs`, `COMMAND_UNITS_PER_TURN`).

## Verified by (ran, 3D `command_cost`, log `🗑️generated/fma/3d-d.log`)
- selectAll admission: 22 -> 6 advances (ceiling 8), 10 host turns. Law passes.
- addNode host turns 84 -> 47 (ceiling 49), patchNode 48, removeSelection 49; select 119 -> 53, select (30 more) 29; profile law passes; 7 pass / 2 fail.
- Still red (3D): `a_single_entity_edit` only on items: addNode copied 667 items vs ceiling 585 (maintenance.store-replacement.quote dominates; not chained); setCamera 78 host turns / 15 settle vs 20 (window-config ladder: lane FMC).
- 2D not run: peer error E0117 in `semio-framework-dsl-record-model` (orphan impl) blocked the build (`2d-d.log`); the edits are shared with 3D.

## Not done
- Store-replacement quote item count (667 vs 585) and the `retire_cold`/`coalesce_cold`, `FOLLOW_WRITER_PATIENCE_UNITS`, `DIGEST_RUN_STEPS`, `retire_owned(leaf)` items (not admission/typed-ingress scope). Parser-record retirement in its own turn not re-landed (note says it fails settle).

INSTALL REQUEST (FMA): runtime Rust (actions chaining, runtime-command, plugin-app-impl handle_command chain) for next wasm/install.

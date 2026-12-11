# FEM maintenance quote and per-command ingress chaining (2026-12-10/11)

Native only, lane `C:\t\mq` (`mq-test.sh`, `-j 3`). Crash at 23:49 interrupted the run; resumed 2026-12-11.

## Findings (3D census, `mq-t0..t3` logs)
- `maintenance.store-replacement.quote` is only the stage label the ladder sets before quoting stage 14 (`cx.set_stage` in `maintenance_ladder_unit_step`); the per-turn "top" rows named after it are whatever the ladder's last pass ran in that turn, so it is a mislabel, not store-replacement work. Store-replacement (stage 14) has no work per command: `store_replacement_target` is `None` and the quote is skipped.
- The window-config cost is publication preparation (setCamera: 286 preparation advances, 174 seal windows, about 190 KB), not the maintenance ladder.
- Selection settle (21 turns): units u109 (83 steps, previous command's parser record) and u25 (64 steps, config-lane retirement), one step per turn.
- The 72/112 host turns were mostly ingress: every typed command spent about 30 to 60 host turns on one-unit admission steps (`typed-source#wire-catalog-record-pending` and the producer/qualification/handoff chain).

## Landed
- `drive_runtime_typed_command` (`🧵️instance/📨️dispatch/📥️staging/🏃️runtime-command`): chains up to 128 admission units per turn while the grant funds them (stops on receipt, cancel, yield, no progress).
- `handle_command` / `handle_command_frame` (`🔌️plugin-app-impl`): same bounded chain around route capture plus dispatch.
- Measured (3D profile, `mq-t3`): addNode/patchNode/removeSelection host turns 72 -> 42, setCamera 112 -> 82; settle turns unchanged (7 / 17); items unchanged.
- Ceilings tightened in the 3D command-cost law (measured +15 percent): `SET_CAMERA_CEILING.host_turns` 129 -> 95, `DOCUMENT_EDIT_CEILING.host_turns` 83 -> 49.

## Tried and reverted
- Chaining item-less ladder passes (u109/u25): no change in settle turns (21), because those retirements post through the context and each pass still ends on one funded unit; reverted, ladder file is back to its original.
- Chaining preparation advances per item in `advance_apply_batch` (setCamera's 286 advances): compiled, never measured (blocked below); reverted.

## Blocked
After the crash the 3D `editor_app` binary fails at app construction in `ingress` (`tool proof catalog ... typed_join=false` for `addNode`) with no change of mine involved: it follows the peer's uncommitted `FEM3D_ONE_SHOT_TOOL_IDS` / BoundedOneShot declaration in the 3D `retained-commands` crate and the manifest custody edits. So the laws were not re-run after the tightened ceilings; the earlier green profile is `mq-t3`. 2D not measured; 2D ceilings untouched. Selection ceiling not tightened (21 turns remain).

## Files
`runtime-command/🦀️.rs`, `plugin-app-impl/🦀️.rs` (framework instance), 3D `⏱️command-cost/🦀️.rs`; inputs `mq-test.sh`, `mq-prep-chain.py` (unused).

NOT READY: 3D editor_app currently fails on a peer's one-shot catalog join, so the tightened ceilings and the ingress chaining are unverified by the laws after the crash; the selection settle's 21 turns are not reduced.

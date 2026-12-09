# 🔎️ Guest Poll phase cost at the document-load plateau (2026-12-09)

Status: INCOMPLETE. Diagnosis done, no fix landed, both probes still FAIL. The gateway build with the profiler succeeded; a note component rebuild (`🗑️generated/note-build-4.txt`, carrying the hydration diagnostic) was started and is still in the graph-slice queue.

## Evidence so far (probe `stall-8`, `SEMIO_GUEST_PROFILE=1 SEMIO_LOAD_TRACE=1`, note export)

Per-poll execution fuel (from `poll N at ...: dfuel`):

| polls | fuel per poll | what |
| --- | --- | --- |
| 1 | 195 M | open |
| 2 to 42 | 19.3 M (25 M every 5th) | DecodeParent, completed 0/1 -> 117/119 |
| 43 to end | 129.4 M (141 M every 5th) | HydrateParent (the guest reports `phase=HydrateParent` at its stall fault) |

- The step from 19 M to 129 M happens exactly when the turn result grows from 3 488 to 9 741 debug bytes (`turn-output ... result-debug-bytes`), i.e. when the archive unit enters HydrateParent. The load stays at `117/119` for 20+ turns while each turn spends 110 M more than a decode turn: progress per turn is zero, cost per turn is constant.
- The depth-8 outer frames of the 200 M-instruction windows are one chain, identical in every window: `semio_owned_poll_v1` (f89512) -> f79523 -> f82539 -> f79508 -> f87839 -> f87160 -> f78280 -> f79518, 98 % of all instructions; self time is flat (top six leaf functions 38 %).
- The guest's own stall ceiling (`ArchiveStallTracker`, 30 s of wall time on an unchanged `completed`) fires at 6 to 8 s per turn after 5 turns, whenever the profiler slows the guest; the unprofiled run reaches `BUDGET_EXCEEDED` instead.

## Profile result (full-stack inclusive/self profiler, stall-9)

- Note, light turn (19.3 M): 66-70 % is the generic JSON turn-output encoder (`OriginalTurnOutput::encode_step` -> `SourceJsonEncoder` -> `JsonBorrowedWriteCursor::step_with_demand`, per-step quote `normal_step_demands_with_copy` plus `control.checkpoint()` / `admit_turn_capacity` for every JSON token).
- Note, post-fault turn (129 M): 97 % is the same encoder re-emitting the ~1.6 KB `plugin.document-load.failed` failure effect (one JSON number per byte) on every turn. So the plateau is not new work; it is the fault/cancel path re-emitting the effect, and the cancel never settles.
- Plateau 118/120: hydration is stuck in HydrateParent with 2 items; ladder steps cost 43 fuel and make no `completed` progress. The new `hydration[phase=.. record=.. fold_completed=.. fold_job=..]` diagnostic (ladder `document_load_diagnostic`, hydration `diagnostic()`) is not yet built into a component, so the stuck item is still unidentified.
- gis create: instance open 1.6 G fuel, second turn 1.3 G, then ~14 M turns that never settle (BUDGET_EXCEEDED at 447 s, 5.63 G fuel). The hot chain after the open is `301698 -> 301695 -> 301728 (turn-output encode, "Source JSON ..." strings) -> 301524 (original effect call) / 470806 (effect reply)`, i.e. the same turn-output encoder path, plus 460694/465692 (large unnamed functions) in the open.

## Probe verdicts (current)

- note export: FAIL (BUDGET_EXCEEDED, plateau 118/120).
- gis create: FAIL (BUDGET_EXCEEDED after 447 s).

## Remaining work (not done)

1. Finish the note build, rerun the note probe, read the hydration diagnostic to find the 2 stuck items.
2. Canonical inline TurnResult encoder (byte-identical to serde_json, fixture plus serde_json/Python oracles), analogous to the existing inline input decoders.
3. Stop re-emitting the fault effect each turn; make the stall ceiling poll-count based.
4. Rebuild gateway, note, gis (one at a time) and rerun both probes.


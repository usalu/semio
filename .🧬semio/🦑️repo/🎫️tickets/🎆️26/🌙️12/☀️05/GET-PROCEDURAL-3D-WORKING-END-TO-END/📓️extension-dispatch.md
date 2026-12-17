# Extension dispatch: findings

## Trace (live, PROBE_DIAG)

1. The preview tick reaches `MountedPreviewTick::step`, publishes the baseline and emits `extension_invocations`.
2. `invoke-extension` effects DO cross the worker boundary and `dispatchInvokeExtensionEffect` loads the math and brep wasm. The earlier "never crosses" reading was wrong: it was only slow (the first invoke effect appeared about 40 s after mount).
3. The stall is throughput, not a broken chain: nodes advanced Vector at about 330 s, then Polygon, then ExtrudeCurve, one hop per about 50 s.

## Root cause

Two retained-work loops advanced exactly one retained item per host turn:

- generation3d `Generation3dFlowEvalWindowWork::step` made one `advance_publication` micro-step per command turn (grant 48 items, fuel 64, one item consumed), so each tick's baseline publication took about 45 s of turns.
- `drive_extension_turn` (plugin reactor) made one `advance_retained_extension_invocation` step per turn. In the extension actor 28 000 of 32 000 turns in 50 s were `extension_invocation` turns with no host-bound output, i.e. an invocation advanced one item per turn.

Neither loop used the quiet slice (`quiet_slice_open`), unlike every other retained-work loop of the turn.

## Changes

- `✏️s/🔌️plugins/🌀️procedural/.../✏️editor/🛠️preview-and-flow-eval-window-command-work/🦀️.rs`: publication advanced in a funded loop within one step, bounded by fuel, cancellation and `should_yield`.
- `✏️s/🔌️plugins/🌀️procedural/.../🧵️preview-eval/⏱️tick-and-resolve/🦀️.rs`: `MountedPreviewTick::publication_pending`.
- `🧰️framework/.../⚛️reactor/🔄️turn/🔌️extension-invocation-and-command-ingress/🦀️.rs`: `drive_extension_turn` repeats the invocation step while it moves fuel or retained stock and the caller's slice is open.
- `🧰️framework/.../⚛️reactor/🔄️turn/🌀️poll-kernel-turn/🦀️.rs`: passes the quiet-slice predicate.
- `🧰️framework/.../🌊️flow/🖥️host/🧪️tests/🔬️unit/🕸️node-graph-surface-and-dag-edges/🦀️.rs`: repaired the broken `include_str!` path of the fixture so the flow-host test binary compiles again.

All diagnostics (host-effects, wire-codec, tick-and-resolve, editor-work probes) were reverted from the saved originals.

## Measured (default example, 7 nodes)

| state | Vector | Polygon | ExtrudeCurve | all 7 Evaluated |
| --- | --- | --- | --- | --- |
| before | 329 s | not reached | not reached | never |
| publication loop | about 100 s | about 150 s | about 215 s | 215 s |
| plus extension-invocation loop (math, brep, generation3d rebuilt) | 135 s | 140 s | 195 s | 195 s |

The journeys budget the expect phase at 6 s for 7 Evaluated nodes, so the chain now completes but is about 30 times too slow.

## Journey table (after all changes, en and de run inside each file)

| journey | en | de |
| --- | --- | --- |
| mount | pass | pass |
| examples | pass | pass |
| inspection | pass | pass |
| evaluate-mesh-workbench | fail | fail |
| evaluate-box-fillet | fail | fail |
| edit | fail | fail |
| undo-redo | fail | fail |
| export | fail | fail |

All five failures are `step-6-expect` / budget 6000 ms: `treeitem Evaluated` has 4, expected 7. The edit and undo-redo live checks (slider Value/Wert, 7 Evaluated) were therefore not reachable.

## Remaining blocker

The dispatch chain is intact; the cost is per-hop latency of about 50 s that two single-item-per-turn loops explained only partly. After both fixes the worker still spends its turns on `typed_operation` (`flowEvalResolve`, "silent" for thousands of turns) and `extension_invocation` sources: the typed operation waits silently while the extension actor advances. Next step: profile the `flowEvalResolve` typed operation (why it makes no progress per turn while the extension runs) and the first hop (about 130 s, includes math wasm instantiation of a debug component). Each Rust change costs a generation3d rebuild of 60 to 85 minutes.

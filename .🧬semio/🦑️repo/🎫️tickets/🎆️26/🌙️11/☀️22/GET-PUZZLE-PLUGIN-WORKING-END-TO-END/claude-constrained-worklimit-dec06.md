# Constrained 2D import work-limit (analysis, no fix landed)

## Findings from the logs
- `work-limit` with `copiedItems 0` / `workUnitsSpent 4014` is not the root failure. It is the CLOSE turn after the probe already failed with `Editor never settled Invocation (50/51 pages accepted)` (log line 41307). The close starts with an exhausted stock.
- Before that, the log shows ~23,500 consecutive pageless polls (`command-pending`, `offeredPage false`) in which the neural receive (`DBGRCV kind=0 phase=0`) decodes exactly one value per poll. Each poll pays fuel -1, items -1, copy bytes about -17. `items` fell 23551 -> ~1550 over 22,000 polls, then the stock hit 0 and the next paid step refused with `work-limit`.
- So the constrained tenure stock (`PUZZLE_ITEM_TENURE`, `maximumItems` x tenures in guest-editor-probe.ts) is drained at one item per turn, and the turn budget (`maximumTurns`) runs out first or together.

## Defect candidates (in `command-ingress-turn/🦀️.rs`, `exchange_generic`)
1. One step per turn: the loop returns when `quiet`. The current source (modified 03:13, after the 02:08 component link) defines `quiet` via `command_turn_is_quiet`, which treats a step whose cost equals the previous step's cost as quiet. A decode of equal-size values always costs the same, so it is "quiet" and the turn ends after one value. The linked component shows the same one-value-per-turn symptom (possibly via `quiet_slice_open`/`should_yield`), so the component does not contain the fix either.
2. `note_command_turn` is called per step inside the loop; if the loop is made to continue on paid steps it must count the idle streak once per turn, otherwise a legit 20k-value decode trips `plugin.command-stalled` (limit 16,384).
3. Capacity: decoded command values stay retained until the command completes, so a 64k-item command cannot fit a smaller finite tenure stock whatever the pacing. A real fix streams the decode page by page (apply and release per page) instead of materialising the whole command value.

## Status
No code change was made: the region is under concurrent edit by another worker (stall detector rework), no native harness reproduces the exchange of a large command under a finite tenure stock, and a component rebuild is needed to verify any fix. Recommended: (a) loop continuation on any paid step (cost != 0) while the slice is open, (b) streak counted once per turn with an aggregate-cost witness, (c) page-streamed command decode for items beyond the tenure stock.

## DBGRCV / DBGPMP / DBGCLN prints
No source file anywhere in the tree (rs, ts, js, wit; excluding generated ticket output) contains `DBGRCV`, `DBGPMP`, `DBGCLN`, or `DBGCLN2`. They exist only in the stale linked component (`🗑️generated/guest-linked-55z37xit/`) and its logs; a fresh component rebuild drops them. Nothing to remove in source.

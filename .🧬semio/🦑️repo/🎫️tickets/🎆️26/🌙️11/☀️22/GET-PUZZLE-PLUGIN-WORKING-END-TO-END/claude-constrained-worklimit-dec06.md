# Constrained 2D import work-limit (analysis, no fix landed)

## Findings from the logs
- `work-limit` with `copiedItems 0` / `workUnitsSpent 4014` is not the root failure. It is the CLOSE turn after the probe already failed with `Editor never settled Invocation (50/51 pages accepted)` (log line 41307). The close starts with an exhausted stock.
- Before that, the log shows ~23,500 consecutive pageless polls (`command-pending`, `offeredPage false`) in which the neural receive (`DBGRCV kind=0 phase=0`) decodes exactly one value per poll. Each poll pays fuel -1, items -1, copy bytes about -17. `items` fell 23551 -> ~1550 over 22,000 polls, then the stock hit 0 and the next paid step refused with `work-limit`.
- So the constrained tenure stock (`PUZZLE_ITEM_TENURE`, `maximumItems` x tenures in guest-editor-probe.ts) is drained at one item per turn, and the turn budget (`maximumTurns`) runs out first or together.

## Defect candidates (in `command-ingress-turn/🦀️.rs`, `exchange_generic`)
1. One step per turn: the loop returns when `quiet`. The current source (modified 03:13, after the 02:08 component link) defines `quiet` via `command_turn_is_quiet`, which treats a step whose cost equals the previous step's cost as quiet. A decode of equal-size values always costs the same, so it is "quiet" and the turn ends after one value. The linked component shows the same one-value-per-turn symptom (possibly via `quiet_slice_open`/`should_yield`), so the component does not contain the fix either.
2. `note_command_turn` is called per step inside the loop; if the loop is made to continue on paid steps it must count the idle streak once per turn, otherwise a legit 20k-value decode trips `plugin.command-stalled` (limit 16,384).
3. Capacity: decoded command values stay retained until the command completes, so a 64k-item command cannot fit a smaller finite tenure stock whatever the pacing. A real fix streams the decode page by page (apply and release per page) instead of materialising the whole command value.

## Superseded status (first pass)
No code change was made: the region is under concurrent edit by another worker (stall detector rework), no native harness reproduces the exchange of a large command under a finite tenure stock, and a component rebuild is needed to verify any fix. Recommended: (a) loop continuation on any paid step (cost != 0) while the slice is open, (b) streak counted once per turn with an aggregate-cost witness, (c) page-streamed command decode for items beyond the tenure stock.

## DBGRCV / DBGPMP / DBGCLN prints
No source file anywhere in the tree (rs, ts, js, wit; excluding generated ticket output) contains `DBGRCV`, `DBGPMP`, `DBGCLN`, or `DBGCLN2`. They exist only in the stale linked component (`🗑️generated/guest-linked-55z37xit/`) and its logs; a fresh component rebuild drops them. Nothing to remove in source.

## Fix implemented (second pass)
- `reactor/📨️pending/⏱️command-stall/🦀️.rs`: `command_turn_is_quiet(silent,cost)` is now stateless: quiet only when silent and cost == 0 (the "equal repeated price is quiet" rule is removed; a decode of equal values pays the same price every turn). New `CommandTurnLedger` (`step` returns whether the step paid; `settle` computes quiet and notes the idle streak once per turn). Tests in the same file: `many_equal_cost_paid_steps_in_one_turn_never_stall`, `a_decode_of_equal_cost_values_completes_across_turns_under_the_stall_limit` (red against the old repeat rule), `turns_without_paid_steps_still_stall`.
- `reactor/🔄️turn/⌨️command-ingress-turn/🦀️.rs` (`exchange_generic`): the exchange loop continues on every paid step while the quiet slice is open and routing succeeded; the streak is settled once when the loop ends.
- PDF editor law and `🧫️cases/🔇️quiet-turns.json` updated to the stateless verdict.
- Runner: `claude-pending-test.sh <filter>` (same lane, pending crate).

## Page-streamed decode
Still missing and outside the ingress crates: the exchange state retains the full decoded command value until the command completes (`PluginCommandIngress::Decoded` owner in `plugin-runtime-ops`/`exchange`), so a 64k-item import needs 64k retained items. The fix is a page-granular decoded command (apply each page's items to the document and release them before the next page) in the decoder/exchange crates and the Puzzle import handler; not implemented here.

## Chunked renderer-file-picker close fault (rerun-renderer-file-picker.log)
All 7 import chunks completed (each in 6 to 7 pageless polls), so the one-value-per-turn defect did not block them. The failure is the later command seq 29 (kind 32, 2 pages, 1 accepted): it stays `command-pending` with zero progress at attempts 255 and 2047 (a true zero-cost stall, not equal-cost decode). The `prior-outcome` close fault follows the failed probe's early close and is downstream of that stall; the stall detector now still faults such a zero-cost command (`turns_without_paid_steps_still_stall`). Root cause of the seq 29 stall (an archive-load command waiting on something that never arrives) is not established and not covered by the test.

## Test status
`claude-pending-test.sh command_stall` is queued behind `repo capacity` (needs 3000 MB, host memory-starved); earlier run (before dropping the repeat rule): 2 pass, the equal-cost-decode test failed as intended. Re-run pending; the turn crate (`claude-stall-test.sh`) must also be re-run to compile-check the ingress edit.

## Verification (green)
- Pending crate `command_stall` tests: 3/3 pass (`claude-pending-test.sh command_stall`).
- Turn crate full lib (`claude-stall-test.sh`): 16/16 pass, including the edited `exchange_generic` loop.
- Not run natively: the PDF editor law over `quiet-turns.json` (heavy crate, not queued).

## Page-streamed decode: remaining blocker
`PluginCommandIngress::Decoding` (plugin-runtime-ops `📥️ingress/🦀️.rs`) assembles all pages, then `protocol::PagedAppCommandDecodeCursor::step_original` produces one `DecodedAppCommandOwner` holding the entire command value (`OriginalDecodedPluginCommand::from_wire`); the exchange (`plugin-exchange`) and the Puzzle import handler consume that whole owner. Streaming requires a new schema-first command shape (page-granular `ImportMaterial` slices applied and released per page) across the protocol decoder crate, the exchange, and the Puzzle handler, plus re-linking the 2-hour component to verify. That is a multi-crate redesign, not done here; no native test with a finite tenure stock was written because no streaming API exists to exercise.

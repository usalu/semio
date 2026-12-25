# Reopening an imported model: `stood still for 30 s in RetireHistory` (25 Dec)

## Found by reading (nothing compiled or run yet)
- The load idle watch compares `progress_mark()`, nine cursors of the hydration. Retiring an owner moves none of them: the history lease is handed to `active` and drained by `drive_active`, the mark stays `phase=RetireHistory edit=1`. So any clean-up longer than 30 s faults, advancing or not. For the same reason the status `completed` stands still (`note_hydration_work` only on a moved mark).
- The fault's receipt (1 620 items, 0.9 MB copied, 1.0 MB released in that one turn) shows the clean-up was releasing when it faulted: it was not blocked on an oversized demand in that turn.
- Not explained: why it needs 30 s. One turn releases about 1 MB, and the history of a 2.9 MB pair should be gone in a handful of turns. Either turns are far scarcer than assumed, or the clean-up repeats work. The law below prints polls and releasing turns per phase and decides this.

## Staged and already in `rm` (`~/.rb/work/reopen-retire/{base,new}`, not in live)
- Hydration counts the turns that released bytes or items of a retired owner (`retired`), the count is part of the progress mark and of the diagnostic. A clean-up that advances no longer faults; one that releases nothing still does. It does not bound a clean-up that releases for ever: the law does.

## Law (`~/.rb/work/reopen-retire/law`, laid into the editor tests by `🐍️reopen-retire-build.sh`)
`a_saved_imported_model_reopens` (`figure.glb` through `ImportModelFile`) and `a_saved_capture_of_twenty_four_photos_reopens`: save, open in a fresh instance, same snapshot, at most 256 polls in the retiring phases, polls and time per phase printed. A finished run is left to the finished-run law, which reloads one.

## Not done
The document is still shown only after its old history is retired. Deferring that means keeping the hydration alive past the store swap; decide after the numbers.

## Why 30 s (read, not measured)
- The browser host polls with `setTimeout` 32 ms (`nextArchivePollTurnV1`), no backoff. A hidden page throttles such timers to 1 s and longer. The guest runs the maintenance ladder from its live clean-up job, one pass per job turn with a time slice of about 8 ms; how many passes a second the browser gives it is not known from the code.
- No retirement that starts over was found: the history lease is put back only when its admission is unfunded. 1 MB released in one turn means the turn's release grant bounds it, so about three turns for this pair. Three turns cannot fill 30 s unless turns are far apart or each is very slow. Open until the law's numbers and a browser run.
- `LoadIdleWatch` counted plain wall time: one long gap between two turns (hidden page, suspended machine, a long task on the main thread) was enough for the fault.

## `STALL_WAIT_CREDIT_US`
Live had the constant with no user; live's own cases (`creditUs`, "one suspended interval counts at most the credit") define it: one observation counts at most 5 s. `rm` did not have it.
- `rm` (in `reopen-retire`): the load idle watch counts at most 5 s per observation, constant and cases added. `StallWait` in `rm` is unchanged: its older ladder cases expect uncapped gaps.
- Live (staged `~/.rb/work/reopen-retire/live/{base,new}`, to land with the fix): the same for `StallWait` and `LoadIdleWatch`.

## Showing the document before the clean-up: not contained, not staged
What holds it back: hydration reports the envelope only after `RetireHistory`, `RetirePack` and the envelope close; the load is `ready` only when its close has retired every owner; the host publishes a reopened document only when `load()` resolves. Skipping the history in hydration and closing it with the load's `close_step` would not show anything earlier, because `ready` still waits for that close. Showing it earlier needs `ready` while owners remain (new state, changed acknowledgement and terminal invariants in guest and host) or a host that publishes at the store swap. With a clean-up of a few turns the gain would be nothing; decide after the numbers.

## Empty Run tab: the second blocker (staged `~/.rb/work/ready-tool/{base,new,law}`, in `rm`, not in live, not compiled)
`tool_run_ready_tool` offered nothing when an app declares several run tools and none is selected. Now: the active utility or tool, else the first run tool of the active mode's `tools` list, else the first declared. The registry keeps declaration order (`run_orders`; the map behind `tool_runs` is sorted) and answers `mode_tool_ids`. The panel says in one line (en, de) that there is nothing to run instead of being empty.
A kept finished, aborted or dismissed run does not block another tool: `ToolRunLane::admit` refuses only while a shared lane is not over and replaces the ended one. In remodel every mode lists the reconstruction first, so it is offered again unless the person has selected the mesh-edit tool itself. Read, not run: no law drives a mesh edit first.
Laws: fixture `readyTool` (Rust), `a_fresh_capture_with_photos_offers_to_start_the_reconstruction` (real editor). No TypeScript implements this rule.

## The laws (25 Dec 01:35, unoptimised native build): all three passed
| Document | History | DecodeParent | HydrateParent | AwaitingMembers (store replacement) | Terminal | Total |
|---|---|---|---|---|---|---|
| `figure.glb` | 1 477 413 B | 1 poll, 0.18 s | not seen (within one poll) | 2 polls, 2.6 s | 1 poll | 3 polls |
| 24 photos | 2 512 172 B | 1 poll, 0.51 s | 1 poll, 0.30 s | 12 polls, 21.6 s | 1 poll | 14 polls |

No poll ended in a retiring phase (limit 256 clean-up polls), so the clean-up is not reproduced natively: the fixture's turns are far larger than the browser's. The law does not record the longest single gap between two polls (photos: 1.8 s on average in the replacement). `a_fresh_capture_with_photos_offers_to_start_the_reconstruction` passed. First run failed in the law itself: files sent through the 64 KiB command wire instead of the action.

## Landed in live, 25 Dec 01:36 (three-way; live's own changes kept; NOT compiled in live)
Backups: `~/.rb/work/land-reopen-ready/live-backup`. One conflict, in `window-kits/🦀️.rs`: live had moved and reformatted `tool_run_ids`; its form is kept, only the order source and the doc line changed.
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧾️document/📜️history/💧️hydration/🚶️hydration-step/🏁️retirement-and-finish/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧾️document/📜️history/💧️hydration/🧬️hydration-types-constructors-and-drive/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⏯️tool-run/🏷️action-outcome-and-labels/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⏯️tool-run/🧵️instance/🔌️ref-reads-and-extension/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⏯️tool-run/🧵️instance/🚀️action-dispatch-and-start/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🗃️document/🗄️document-archive-load/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🗃️document/🗄️document-archive-load/🧪️tests/🧍️idle-watch/🔣️.json`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️tool-run-part-1/📖️reader-windows-and-panel-fixtures/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🧫️fixtures/⏯️tool-run/🔣️.json`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window-kits/🦀️.rs`
- `✏️s/…/📚️examples/🛰️synthetic-orbit/🧪️tests/🧩️example/{♻️reopen,🧭️ready-tool}/🦀️.rs` and two `include!` lines in that folder's `🦀️.rs`

## The 21.6 s of the 24 photos in the store replacement (read, not measured)
- A poll is one maintenance pass plus one status poll; under the fixture's grant a pass runs for as long as its budget allows, so 1.8 s is the size of the fixture's turn, not a cost that belongs to a poll. The number that counts is the total.
- The replacement validates and seeds every edit, then either commits it (history head current: one digest of that edit) or folds its operations first. Each edit is digested once, over its own bytes; no step was found that rehashes or checks the whole history once per photo. Whether these loads opened from the head is not recorded by the law.
- One clear waste: `ArtifactCanonicalRecordDigest` encodes through a one-byte buffer (`let mut output=[0]`), so every byte of every edit is one cursor step, in two passes. Staged as `~/.rb/work/digest-chunk/{base,new}` (64-byte runs, law `a_long_text_is_digested_in_runs`; not compiled, not in `rm` or live). How much of the 21.6 s it is, is unknown: label documents of 3.4 MB replay in under 2 s through the same code. Sample the law binary before counting on it.
- The reopen law now records the longest gap between two polls and its phase (live copy and `reopen-retire/law`; not compiled).

# 🧭️ Handover: turns, grants and stock (26 Dec)

For an agent starting fresh. Line numbers are of `~/.sbc/s-v19c`. Paths below: `T` = `🧰️framework/🔨️modules/🎭️actor/🎟️retained-turn`, `J` = `🧰️framework/🔨️modules/🧵️job`, `R` = `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin`, `S` = `/private/tmp/claude-501/s/558858879920/scratchpad`.

## How a turn's grant comes about

A grant has five axes: items, copy, capacity, release bytes, depth (plus fuel and a deadline).

1. **Host stock.** One finite pool per page, `KernelOriginalResourcePool` (`T/🟦️.ts:29`), only subtracts (`admit`). The renderer's pool and the per-actor operation (2^31 on every axis, fuel 2^40; pool 2^52) are in `🧰️framework/🔨️modules/🖼️canvas/🧵️renderer-work/🔣️stock.json`. So 4,096 successions per page load, all actors together.
2. **Host Source.** `OriginalOperationSource` (`T/🟦️.ts:54`) issues the remaining grant with each turn and subtracts the receipt's `spent`. Below 1/16 (`floorDivisor`) new work faults `plugin.original-stock-exhausted`.
3. **Succession (the only refill).** `OriginalStockSuccession` (`T/🟦️.ts:215`) draws a fresh operation (`T/🏛️bootstrap/🟦️.ts:18`) and admits it in the guest. Never while a job is unsettled or output is held. v19 renews when more than a quarter of any axis is spent (`next-page/67`, `renewalDivisor`), or on starvation (`observeTurn`, `R/🌐️browser-bundle/🏗️materialization/🌉️component-bridge-source/🟦️.ts:341`, `next-page/63`).
4. **Guest actor ledger.** `T/🎟️context/🦀️.rs:106`: refuses a turn whose grant exceeds its own remaining (`renewed its physical source authority`).
5. **Guest return Source.** A second ledger (`J/📬️outcome/🪙️budget/🦀️.rs`): `succeed` at :29, `renewable` at :265. Its `spent` re-syncs to the turn's origin only while it holds no claim or hold. MEASURED: the guest runs dry at about half the host's figure (guest items 1,073,461,914 against host 2,147,184,686). WHERE the half comes from is not found.
6. **Turn view.** `retained_grant_at` (`J/⏱️context/📒️ledger/🦀️.rs:150`) = min of turn issuance, policy slice, Source total, Source stock after holds. `retained_axes_text` (:139) prints every layer: use it (`next-guest/82` adds it to the stall line).
7. **Slices and floors.** `reserve_turn_floor` (:273) holds items and release back for typed operations. The mounted owner's policy `INTERACTIVE_COMPONENT` (`R/🏇️mounted-owner/🦀️.rs:57`): 64 items, 1 MiB release (64 MiB with 58), maintenance 4,096 items. Job IO lends halves (`R/⚛️reactor/💼️jobs/🚪️io/🦀️.rs:81`). Batch slices are `max(floor, turn remaining / 16)` and can be huge: never rely on the clock alone.

## The fault family and the rule against each

| Patch | Fault | Rule |
| --- | --- | --- |
| 59 (+57, 58) | a denied unit inside a batch spins: nothing spent, only items or clock end it; the 30 s idle ceiling fails the load | a batch ends after units that move nothing; a piece above the batch grant is quoted and granted alone |
| 63, 67 | a pending command starves: the page's starvation test demanded idle ingress; renewal came after the guest's half was dry | progress is never "fuel"; renew early, between commands |
| 72 | a receipt SMALLER than what was posted fails the turn: actor trap | the operation fails with a notice, not the turn |
| 76 to 78 | stall detector counted fuel as progress; cleanup ran before input; a standing command held the lane | progress = frames, retained items or bytes; input first; settle and free the lane |
| 79 | a full 256-slot job table waits for ever; one blocked parked session stops the drain | never answer "pending" for a full table (only logged so far); pass blocked entries |
| 80 | quote and step disagreed (`body` 0 against 4,096) in the cold fold | quote with the body you step with. NOT GREEN: the law still fails with the same refusal; check for a stale `semio-os-spr` unit before believing it |
| 81 | child-group publication stands still or a piece exceeds its share | name the step; a turn of its own; above a whole turn fail at once. JSON copy of 1,000 objects still refused: `interactive-job.publication-stalled ... private child group publication [1,0,0]` |
| 87 (layer trap) | `job child receipt exceeds original remaining retained grant`: receipt LARGER than the grant, turn Err, actor trap; 72 does not cover it | a child is lent from the same figure its receipt is checked against (cause not found) |

Where a refusal becomes a trap: `post_retained` (`J/⏱️context/📒️ledger/🦀️.rs:212`) returns Err; `collect_original_publication_receipts` then `retain_refused_publication` (`R/⚛️reactor/🔄️turn/🩹️reconcile-drive-and-publication-receipts/🦀️.rs`, callers in `⏱️turn-execution-and-poll-entry`, `📥️receiving`, `⌨️command-ingress-turn`) makes the turn Err.

## Running a law

- One small job at a time; ask who owns the native queue first. `CARGO_HOME=$HOME/.sbc/cargo`, offline, `production/granted.sh <MB> <cpu>`.
- `S/w59/t81.sh <name> <manifest folder> <cargo test args>` (tree `~/.sbct/s`, `MEM=` for the request; editor tests need 2,200 MB; log `S/w59/<name>.log`).
- **Stale units.** Trees sharing `~/.sbct/ct/b` reuse each other's units (details in `compile-tests.md`). Use one build folder per tree. A result counts only if the log says `Compiling` for what changed, the binary is newer than the patch and `running N tests` has N > 0.
- TS laws: `bun test "./<path>"` with `SEMIO_TEST_ARTIFACT_DIR` set, `~/.local/share/semio/launcher/bin` on PATH; `~/.sbct/s/node_modules` needs links for missing packages.
- `~/.sbct/s` holds v20 state (80 to 82 applied). Never edit `~/.sbc/s*`.

## v19.1

List: `next-guest/ORDER-v19.1.md` (72, 85v19, 87, 87b). `S/w59/chain191.sh` is running: waits for `fx/reload.sh`, clones `s-v19c` to `~/.sbct/v191`, builds into `~/.sbct/ct/b191`, runs layer, large_edits, view_model, receipts. Output `S/w59/chain191.out`, full logs `S/w59/v191-*.log`. It does not start below 15 GB free; delete `ct/b191` and `ct/t191` afterwards.

- **Compile error:** fix it in the owner's patch (85v19: af140f78b8a0eac7f; 87: mine), rerun.
- **layer law prints `job receipt refused at <file:line>`:** that line is the site; compare the figure the child was lent with `retained_grant()` there. Fix as 88, plus the net: that Err must end the job or operation with a notice.
- **layer law passes (likely: only 150 of 520 objects):** build the v19.1 guest with 87 and have a6d026a51b2c2ca5f change the layer of 500; the console line names the site and the axes.
- 87 is diagnosis only and stays harmless in a shipped build.

## Open questions

1. Where the guest's half comes from. Candidate: the return Source's holds or non-renewable spent; one reproduction with 82 answers which layer.
2. Closing paths fault instead of waiting when stock is short (`original close demand exceeds the remaining Source grant`, `J/♻️retirement/🎟️context/🦀️.rs:14`).
3. The pool gets nothing back. Small change (read, not written): in `KernelOriginalBootstrapStock.receive` on a successor receipt, and at `returnClosed`, give the remainder back to the pool. It reverses the stated "unspent remainder is forfeited" and laws that expect the pool at 0.
4. About 7 MB of copy CHARGE per undo step with 25 boxes (115 KB per turn). Probe: `speed-tools/copied-bytes-per-call-site.patch` on `a_session_takes_a_thousand_commits_with_undo_and_redo`, print `retained_byte_sites_text()` every 64 MiB; report the three largest with file:line in `speed.md`. Not run. It rebuilds nearly everything; restore the ledger afterwards.
5. The second v19c-era candidate, the 256-slot job table, was refuted for the undo hang; 79 stays as protection.

**Update:** `chain191.sh` was terminated while cloning (nothing built or tested). `~/.sbct/v191` is a PARTIAL clone and the script would reuse it: remove that folder before running the script again.

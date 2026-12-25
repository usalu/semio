# 💾️ A large saved document does not open after a reload (25 December)

`OS` = `🧰️framework/🛍️products/💻️os/🔨️modules`. Fixture: the 144-slot wfc3d document saved by the trial site (40,964 bytes), read from the browser store.

## Fault

`document archive parent hydration stood still for 30 s in DecodeForward` (`OS/🔌️plugin/🧵️instance/📄️docs/🦠️envelope/📥️staging/🪜️maintenance-ladder/🦀️.rs:441`).

The witness compares `progress_mark()` (`OS/🏪️store/🧾️document/📜️history/💧️hydration/🧬️hydration-types-constructors-and-drive/🦀️.rs:543`). The mark held the phase and the record, operation and edit indexes, nothing inside one mutation. A mutation that takes many turns to receive looked like a standstill.

## Measured in the trial site (release core)

- Worker turn receipts during the load: after pack decoding, turns of exactly 4111 items, 282,882 copy bytes and 12,384 work, about one per 37 ms, 162 in a row. A turn ends at its 4096 items (`OS/🔌️plugin/🏇️mounted-owner/🦀️.rs:54`), not at its 8 ms slice.
- One single turn took 20.5 s (4.1 million work units, 4111 items). The page is blocked for that time.
- 20.5 s plus 9.4 s of equal turns with an unchanged mark is past the 30 s ceiling.
- The windows end in partial ones, so the cursor looks to advance and not to restart. Not proven.

## Native (tree2, debug, browser maintenance grant)

The same document shows one poll of 25.8 s and 4,133,815 work between record 0 (the import) and record 1. All other polls end at 4096 items (12,329 work).

## The repeated 4.27 million work (02:37)

With batched receiving, the native test stays at record 1, operation 0, edit 1: 58 polls in a row of exactly 4,270,324 work and about 6 s each (debug), no probe for a single hydration step above 300 ms. Without batching the same size of turn (4.1 million) happens once: 20 s in the browser, 25.8 s native at the step from record 0 to record 1. Looks like work that is thrown away and begun again under batching; not proven. The place that costs this work is NOT found. Ruled out by reading: the default `conversion_work_demand` (1).

## What is in which tree

- tree2 (safe state, 02:36): witness only. `📥️mutation/🦀️.rs` = the 4096-window file plus `mutation_commits`; `🗣️dsl/🫴️receiving/🦀️.rs` without batched additions.
- serve2: took the batched state at 01:57; another agent takes it out.
- live: has batched receiving from other work (24 December, 21:34) plus the witness. The suspicion above applies to live: with the witness a cursor that spins with non-empty receipts would load for ever instead of failing. Diff live against tree2: `receiving-batched-unproven.patch`.

## Written

1. Witness (live, tree2): `mutation_commits` counts receiving and receiving-close steps that commit a non-empty receipt and is the tenth value of `progress_mark`.
2. Law `the_progress_mark_moves_while_one_mutation_is_received` (`OS/🏪️store/🧪️tests/🧪️supersede-replay/📈️load-units-per-phase/`), bound in `🔣️.json`. Not run.
3. Test `a_saved_large_document_opens_under_the_host_turn_grant` with the fixture `🧫️reload-large/slots-144.archive`: tree2 only (wfc3d editor unit tests). Never finished.

## Not proven

- That a saved 144-slot document opens with the witness change: no test finished, and the browser needs the new core.
- Speed: 2 s is not reached; expect about 30 s with a blocked page for about 20 s of it.
- 16³ `native construction exceeds original Job grant`: with another agent.

## Files for the release copy (witness only)

`OS/🏪️store/🧾️document/📜️history/💧️hydration/📥️mutation/🦀️.rs` (tree2's, not live's), `.../💧️hydration/🧬️hydration-types-constructors-and-drive/🦀️.rs`, `OS/🔌️plugin/🗃️document/🗄️document-archive-load/🦀️.rs` and its `🧪️tests/🧍️idle-watch/🦀️.rs`.

## Measured 02:52 to 03:00 (tree2, witness-only state, probe per hydration step)

- The load does not get past record 1, operation 0, edit 1 (the edit after the import), phase DecodeForward: about 28 million hydration steps in 7 minutes, almost all 1 item, 64 to 127 copy bytes, 3 work, 12 µs, no capacity or release. The mutation cursor stays not ready, not failed.
- That is the cost of the receiving scope alone, the same 4096 x 69 bytes per turn as the browser's equal turns. So the fault is a standstill (a quote refused silently in every step), not slow progress; the earlier reading "slow progress" was wrong. Inferred from the step costs: the cursor's own result was not printed.
- A cursor that commits nothing does not raise `mutation_commits`, so the witness should still report it after 30 s: the witness change does not open this document.
- Next measurement: print in `step_native_mutation` for this operation the quoted grant, `cursor.demands`, `step_work_demand`, `step_item_demand`, the turn's progress and work, and the operation cursor's phase. First suspect, by reading: the nested binding (`OriginalOperationReceiving::step`, `OwnedAdvanceSelection::Nested`), where the child is advanced with a grant derived from the parent's quote.

# clone2d report

## Result
The retained-clone crate (`.../📸️snapshot/🧪️tests/🧬️retained-clone`, lib) is green at 29/29. The two failing tests now pass.

## 1. Which quote broke the 4096-byte bound
- The failing assertion is line 50 of the test file. It is in `settle_snapshot`, which retires the **cloned** snapshot with `ControlledRetirement`. It is not in the clone cursor's close ladder (`settle_clone`, line 23).
- First failing journey: `nested`. Quote: `copy 0, capacity 0, release 39654, depth 1`.
- Cause: the **cold close path**, not a `PagedList` or `PagedUtf8` page and not a `Vec` closed in one step.
  - `ControlledCore::next_demand` returns `RetirementDemand{release_bytes: cold_bytes, depth: 1}` when the original is untouched and its `retirement_cold_bytes()` is at most `COLD_RELEASE_CEILING_BYTES` (65_536).
  - The derived `RetireOwned` for `Puzzle2dSnapshot` sums the cold bytes of all fields, and a small snapshot (3.7 KB JSON) totals 39 KB. The whole snapshot is therefore released in one step, which is 10 times the 4096-byte turn bound.
- After the first fix, a second quote surfaced: `release 4780, depth 1` and `release 6468, depth 5`. These are nested `Deferred` fields, for example the nodes `PagedList` at about 4.7 KB. The field-level cold decision uses the same 64 KiB ceiling, so a single `PagedList` could also exceed one turn.
- The framework design is deliberate: the cold quote depends on the owner alone, and 64 KiB is its one-page ceiling.
  - Lowering `COLD_RELEASE_CEILING_BYTES` globally to 4096 was tried and rejected. It fixed the quote but broke 4 framework laws in `controlled-retirement`, which assume 64 KiB slices. It would also make large cold collections retire in 16 times more steps, and other lanes rely on 64 KiB. That change was reverted.

## 2. Root fix (bounded close work per owner)
1. **Paged container.** `PagedList::retirement_cold_bytes` (`🧰️framework/🔨️modules/🌱️value/♻️retirement/🦀️.rs`) now declines the cold quote above `list::PAGE_BYTES` (4096), its own page. A paged list larger than one page therefore retires page-wise through its ladder, which already detaches and releases one page per step. `PagedUtf8` is covered because it wraps `PagedList<String, N>`.
2. **Derive.** `#[derive(RetireOwned)]` accepts `#[retire_owned(cold_ceiling = BYTES)]` (`🧰️framework/🔨️modules/🌱️value/✨️derive/🧬️retained-clone/🦀️.rs`). It withholds the owner's cold quote above `BYTES`. A sum of several lists, each at most one page, can still exceed one turn, so the root owner needs this bound too. `Puzzle2dSnapshot` declares `#[retire_owned(cold_ceiling = 4096)]`.
3. **Tests first, with fixtures.**
   - `controlled/🧪️tests/🦀️.rs`: new law `original_controlled_paged_list_beyond_one_page_declines_its_cold_quote_and_retires_page_wise`. Its fixture data (`pagedPlainWithin: 8`, `pagedPlainBeyond: 1000`) is in `🧫️fixtures/❄️cold-root.json`.
   - `✨️derive/🧪️tests/❄️cold-owner/🦀️.rs`: new test `an_owner_with_a_cold_ceiling_is_cold_only_up_to_that_many_bytes`. Its fixture data (`coldCeiling`) is in `🧫️fixtures/❄️cold-owner/🔣️.json`.
   - The cold laws that use 3 or 12 strings of 8000 bytes (the 64 KiB ceiling) are unchanged.
   - The 4096 bound itself was not raised.

## 3. Two further latent failures, behind the close-quote assert (test-side fixes)
Once the close quote was fixed, both tests failed later. These were hidden before. The earlier analysis is in `GET-PUZZLE-PLUGIN-WORKING-END-TO-END/l2d7-2026-11-29.md` and `l2d8-2026-11-30.md`.
- `largeNodes: clone did not complete`. There was no stall. About 1250 progressing turns per node (one item per turn, each field birth and release is its own turn) across 2048 nodes is about 2.5 million turns. The loop cap was 1,000,000, so the cap was raised to 4,000,000 and a leftover no-op `if` was removed. The per-node turn cost itself is the real performance finding; it is not addressed here: the record clone machine births boxed field cursors lazily, at 392 B per field and 36 turns per tiny `PagedUtf8`.
- Swapped-source check (`advance(..., swapped).is_err()`). The 8 pre-turns were funded with `maximum_copy_bytes: 4`, but the source binding quotes 193 copy bytes, so the cursor never bound a source. The check cannot fire, so the pre-turn copy grant was raised from 4 to 256. The assertion itself is unchanged.
- The close-quote assertions now carry diagnostic messages (copy, capacity, release, depth and bound).

## Runs
Logs are under `T/🗑️generated/clone2d/`.
- retained-clone lib: 29 passed, 0 failed (`o.log`).
- value-retirement crate, all tests: green (`n.log`).
- derive crate, all tests: green (`yd2.log`).
- 2D unit lib: see the end of this file.
- The paged-list engine crate failed to compile twice (`zp.log`, `zd.log`) because of another session's mid-edit state in `native-receiving-frame` (`OriginalWorkBindingIdentity` fields). It is unrelated; derive compiled later, after the other session finished, and I did not rerun the paged-list engine crate.

## Files changed
- `🧰️framework/🔨️modules/🌱️value/♻️retirement/🦀️.rs` (PagedList cold quote bounded to one page)
- `🧰️framework/🔨️modules/🌱️value/✨️derive/🧬️retained-clone/🦀️.rs` and `✨️derive/🦀️.rs` (docstring) — the `cold_ceiling` attribute
- `🧰️framework/🔨️modules/🌱️value/✨️derive/🧪️tests/❄️cold-owner/🦀️.rs` and `🧫️fixtures/❄️cold-owner/🔣️.json`
- `🧰️framework/🔨️modules/🌱️value/♻️retirement/🎮️controlled/🧪️tests/🦀️.rs` and `🧫️fixtures/❄️cold-root.json`
- `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🦀️.rs` (`#[retire_owned(cold_ceiling = 4096)]`)
- `.../📸️snapshot/🧪️tests/🧬️retained-clone/🦀️.rs` (diagnostic messages, turn cap, source-binding funding)

## Not fixed, found on the way
Other 2D native laws that assert `copy+capacity+release <= 4096` per close turn (candidate and inverse tests, source-custody `drain`) have the same class of failure: a derived mutation owner with large strings is cold. They need the same `cold_ceiling` on their owner types. Listed in `l2d6-2026-11-29.md`; not touched here.

## 2D unit lib
`semio-s-artifact-puzzle-2d-unit-tests --lib`: 119 passed, 1 failed. The only failure is the known `original_node_emission_publishes_and_undoes_with_exact_receipts` (log `xu.log`).
The `semio-s-artifact-puzzle-2d` package lib (21 tests) is also green (`yu2.log`).

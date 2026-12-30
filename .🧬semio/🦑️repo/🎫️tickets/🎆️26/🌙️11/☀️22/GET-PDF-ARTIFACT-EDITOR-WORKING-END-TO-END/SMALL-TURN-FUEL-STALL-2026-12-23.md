# Import that never settles at small turn fuel: cause and fix (2026-12-23)

This replaces the three unproven candidates in `EXPORT-COPY-ANALYSIS.md`. None of them is the cause.

Paths: `I` = `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/🚪️io/📥️import`, `P` = `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin`.

## Cause at fuel 512 and 256: a decode that needs the whole file's fuel in one turn

- `admit_pdf_natural_decode` and `build_pdf_natural_decode` (`I/🔁️controlled/🦀️.rs`) chose the framework's synchronous branch for every file of up to 4096 bytes.
- That branch (`P/📜️declaration/📥️natural-file/🦀️.rs`, stage `Decode`) sets `units = byte_length` and yields while `units > fuel_remaining`.
- The test file has 963 bytes. A turn of 1024 passes, a turn of 512 never does, so the job yields forever.
- The paged browser route always used the step-by-step decoder and was not affected.

### Evidence

- The test binary of the `lf-all3` build was run and sampled during the stall at fuel 512 (`🗑️generated/large-files/stall-sample.txt`). Within the job, the samples are `JobOutcomeBorrow::admit_yield` reached from one return address, after `set_stage` and the `max` of `byte_length.max(1)`. That expression exists only in the synchronous branch.
- No sample contains the Pack export, genesis adoption or the PDF decoder.
- The recorded turn cost fits: 89 items and 4,317 copied bytes per turn is 49 bytes per item, while every Pack export action accounts at least 64.
- The earlier observation that the decoder's trace never reached call 4096 fits too: this route never called the decoder.

## Fix (PDF import crate, applied)

- Every PDF goes through the step-by-step decoder, whatever its size. The two admission functions share `admit_decoder`.
- One contract unit now covers the costliest indivisible step of a lift run (`BODY_BYTES_PER_UNIT`), so a turn with one unit of fuel advances. Spending more than the turn's fuel is not possible instead: an overspent work loan is refused as a fault.
- New test `a_small_file_decodes_under_every_small_turn_fuel` (import `component::controlled`): all fuels of the neutral fixture `⛽️work-limit-sweep`, down to 1. The result must equal the cold decode, and an independent reader must count the same pages.
- The route test now gives the fixture scope one full turn before it retires. Below fuel 128 the scope could not pay its own cleanup, so the lower fuels never ran.

State: written, **not compiled yet**. `lf-copy` covers the new test, `lf-fuel` the route test.

## Cause at fuel 192 and below: framework, fix planned

Found by reading. The boundary was then measured with the same test binary: 255 stalls at intake, 256 passes it, which is exactly the condition below. A stack profile of this stall was attempted three times and produced no samples.

| Place | Condition | Effect |
| --- | --- | --- |
| `P/🧵️instance/🏪️stores/📥️staging/🧷️command-routes/🪪️seed/🦀️.rs:41` | `fuel_remaining() < 256` returns `false` | intake never finishes below 256 |
| `P/🧵️instance/🪆️children/📍️query-frame/📖️root-read.rs:110` | flat `4 * (names) + 64` | not on this route, same pattern |

### Prepared change: `SMALL-FUEL/small-fuel.patch` (applies, not compiled)

1. Seed: the clock tail is hashed in funded steps like the actor bytes, the final step costs one unit. The flat 256 is gone. Same seed as before.
2. Natural-file job, synchronous branch (still used by other formats): the `Account` stage has already charged one unit per source byte over as many turns as needed, so the later check for the whole file in one turn charged the same bytes twice. The check and the second charge are removed. `decl-surface` shrinks by 281 bytes.
3. Test: the seed under fuels 1, 2, 31, 64, 255, 256 and 4096 equals the vectors, which were recomputed with an independent SHA-256.
4. The neutral seed fixture was stale: its recipe and both vectors left out the sequence number that the code hashes. Corrected.

Still open: no test of its own for step 2 (the route test does not reach it any more for PDF; a synchronous testkit codec would). The route test over the whole sweep has to show whether more flat prices exist below 192; `root-read.rs:110` has one that is not on this route.

Until this is applied, `media_route_opens_a_pdf_under_every_small_turn_fuel` is expected to pass for 4096 to 256 and to fail from 192 down. The fixture is not weakened.

# Region operations: calculation against accounting (2026-12-23)

Sources only. Nothing was compiled or run; every number below that is not from the profile is an estimate from reading.

## What "inside BlockingTurns" means

The calculation runs inside the turn's closure, so the 32 of 38.5 s contain both. The functions the profile names (`pair_next_demand`, `physical_work_units`, `remaining_work_units`) are not area maths: they quote and fund the retirement of a finished `BooleanJob`.

## How a region operation is driven (`🧱️regions`, `run`)

| Phase | Work per turn | Turns |
| --- | --- | --- |
| Arrangement (`BooleanJob::advance`) | up to 4096 steps, but a turn also ends on every vector reallocation (`reserve_vec` leaves a pending demand) | about one per new grid cell and outgoing cell, so of the order of the vertex count |
| Retirement of the scratch data | one `close_step`, which for a plain vector over 64 KiB releases **one element** | of the order of all elements of all scratch containers |

**Cause of the retirement count (clear from reading).** `run` quotes each turn starting from `body = 0` and raises `body` to the quoted `copy_bytes`. A plain `Vec` or paged-list cursor releases `max((body - 8) / size, 1)` elements, so the quote settles at exactly one element. Vectors up to 64 KiB are cold and go in one step; only the large ones pay, which is why cost jumps with model size.

**Second cause.** `Edge` owns a `NumericIndex`, which has no cold quote, and the index `Node` declares no element copy size. So `Vec<Edge>` (len > 16) is never released in slices: every edge goes through its own cursor over several turns, however large `body` is.

## Cost of one turn and one step

| Item | Per | Finding |
| --- | --- | --- |
| Clock, host import | - | none in `BlockingTurns` or the job |
| Moved state | - | none; the job stays in place |
| Authority, loan, receipt, producer, reply, settle | turn | built and torn down each time |
| `RetainedWorkLedger::new` | advance turn | zeroes 64 hold slots (about 2 KiB) |
| `control` callback, progress copy | advance turn | one each |
| Demand quotes | retirement turn | `next_demand` called several times, recursing through a pair tree of depth about 7; a slice of drop-owning elements walks its elements on every call |
| Hold table scan | vector push | `vec_slot` scans all 64 slots before taking one |
| Receipt copy and compare | step | small |

**Quadratic scans: none found.** Intersections and inside/outside tests use a bounding-volume tree over Morton order, vertex merging a grid. `regions_from_path` recomputes outer areas inside `min_by` for every hole (holes x outers x vertices), outside the turns. No repeated normalisation.

## Patch

`regions-turns-1223.patch` (against `~/.frz/bim`) and `regions-turns-1223-live-corrected.patch` (live tree, where the same loop is now `RegionJob::retire`). Both pass `patch -p1 --dry-run`. The earlier `regions-turns-1223-live.patch` does not compile: the live tree has no `ColdClaims` / `retirement_cold_claim`, so the corrected patch drops that method. Index values that own heap (the grids' `Vec<usize>`) stay one entry at a time. Tests that expect exact retirement turn counts will see lower numbers; not all of them have been checked.

1. `RETIREMENT_CHUNK` = 64 KiB: the quote starts there instead of at 0. Still one item per turn and a bounded chunk; cancellation and progress are unchanged (retirement never reported either).
2. `NumericIndex` gets a cold quote from its node list, and `Node` declares its copy size when it owns no heap. This affects every user of the index; tests that count its retirement turns may need new numbers.
3. An ignored benchmark, `🧱️regions/🧪️tests/⏱️benchmark/🦀️.rs`.

Results stay bit identical: both changes act only after the result has been copied out. The benchmark asserts it against an unaccounted run.

## Benchmark

`repo cargo test -p semio-framework-2d-regions --release -- --ignored --nocapture region_turns_benchmark`

Cases: rooms of a floor with 20, 100 and 500 walls (floor minus walls), and a union of 200 section rectangles. Per case it prints total, calculation (time inside advance closures), overhead around advance, retirement (inside and around), both turn counts, and a plain run (the whole job in one turn, dropped without retiring). The plain run still pays the per-step ledger checks; there is no arrangement without them.

Run it once with the hunks of items 1 and 2 removed and once with them.

## What the benchmark has to decide

| If it shows | Then |
| --- | --- |
| Retirement turns stay near the element count after the patch | a cursor still releases one element per turn; `[f64; 2]` or `Edge` not quoting cold is the first suspect |
| Retirement time small, many advance turns | stop ending the turn after a successful reallocation |
| Retirement still of the order of the vertex count | the grid (`NumericIndex<(i64,i64), Vec<usize>>`) and `outgoing` own one vector per entry: store the 16 ids of a grid cell inline and chain outgoing edges through `Boundary` in insertion order (keeps tie-breaking, so results stay identical) |
| Plain run close to total | the calculation is the cost: then profile classification (one tree query per atomic edge) |

Not looked at: why the same fields are derived twice in separate cold sessions (about 17 s of the profile).

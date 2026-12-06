# Scene crates green (2026-12-06)

Paths below: `S` = `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎬️scene`, `G` = `✳️any/🧬️schema/🧮️geometry`, `IO` = `✳️any/🚪️io/📤️export/🧵️serializers`.

Final run: `repo cargo -- test -p semio-s-artifact-draw-drawing-scene -p ...-scene-paint -p ...-scene-mounted --no-fail-fast -- --test-threads=1`.

```
scene   test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
mounted test result: ok. 15 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 13.11s
paint   test result: ok. 42 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 308.30s
```

## Causes and fixes

1. Mounted, all 15 tests aborted at store close (predates today's changes). The test helper `return_reads` (`S/🧵️mounted/🧪️tests/🔬️unit/🦀️.rs:88`) closed the store's returned read with a plain `close_step`, which an `ArcRootRetirement` refuses ("store root retirement requires its borrowed producer", `arc-custody/🏭️factory/🌳️root/🦀️.rs:193`). The panic left the registry's retirement open, so the thread-local drop aborted. Fix: drive the returned box through `artifact_retirement_box_close_step`.
2. Mounted `mounted_publication_closes_the_previous_picture...` (2 shells instead of 1; caused by today's patch publication). The patch moves the previous scene out, so the superseded shell has nothing pending and `close_step` never visits it. Fix: `S/🧵️mounted/🦀️.rs:162` reaps the shell at publication when `begin_close` leaves it empty; one with pending work retires through its funded ladder.
3. Paint `painted_scene_pairs_owned_plan_and_complete_indexed_cache`, 16 unfunded released bytes (not the batched wrapper). `S/🔍️trace/🦀️.rs:86` birthed the mask `Arc<Vec<u8>>` behind a hand-computed guard that disagreed with `arc_new`'s own `arc_ready`; `arc_new` refused ("shared birth authority missing") and the error path dropped the 16-byte mask buffer. Fix: the guard is `slot && arc_ready::<Vec<u8>>()`, so a short grant gets a correct quote and retries.
4. Paint picking `painted_query_neutral_regions_are_granted_and_borrowed` (predates today). (a) `G/🎯️picking/🎨️paint/🦀️.rs:65,72` re-read a segment after each capacity reservation (5 reads, 3 expected): the segment is now held across the retry (`held`, l.24). (b) Direct-outline rings carry holes: the hit tested each polygon's winding on its own; it now sums winding over all polygons and applies the nonzero rule once (l.72, `boundary||winding!=0`).
5. Paint stroke tests: the single-pass union leaves more to retire than the shared fixture stock funds. `S/🎨️paint/🧪️tests/🖊️stroke/🦀️.rs:16` `big_work()` is a larger finite wallet. Reference area tolerance `REFERENCE_GRID` (l.24) for the fixed-point third-party `i_overlay`.
6. Paint `prepared_regions_created_round_ellipses...`: the 2M turn cap was below the grant-1 turn count; the cap is now 50M, as in `measure`.
7. Paint flatten-child close: the former ladder of more than eight steps is gone since the Dec 2 controlled retirement rework (cold owner retires in one item; the job does not use the batched turn). The test (`S/🎨️paint/🧪️tests/🔬️unit/🦀️.rs:54`) now asserts exactly one funded item and release equal to the quote.

## Stroke
Wave-tree versus single pass, ellipse 2 888 641 against 2 093 325 work units, identical regions: `stroke-single-pass-union.md`. The wave-baseline copy is deleted. Direct-outline stroke work was finished by another agent and runs green here (`BUDGET` there is 700 000).

## Batching
`advance_original_scene` was not the cause of any failure.

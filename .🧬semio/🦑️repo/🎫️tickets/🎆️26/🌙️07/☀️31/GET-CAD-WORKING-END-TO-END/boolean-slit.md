# Boolean after fuse: imprint cycle (boolean-slit)

## Finding (measured, differs from the slit hypothesis)
- New test `booleans_after_a_fuse_keep_their_volume_and_validate` (unit crate `semio-framework-3d-brep-boolean-unit-tests`, fixture `🧪️tests/🧫️fixtures/slit-union/🔣️.json`, oracle `$T/gen-slit-fixture.py`, coordinate-compressed volumes) ran 10 cases before the fix: 8 pass, 2 fail.
- The 2 failures are the three-way chains (`fuse(fuse(a,b), d)` then intersect/subtract). Fuse then intersect/subtract, stacked-offset fuse, box split of the union (upper/lower), fuse-then-fuse with coplanar tops all passed already.
- The failing face is the fused top face (a single L-shaped face, no unmerged slit: every half in its ring is used once). The pending imprint chord (-1,-1)->(1,-1) runs partly along the boundary edge (1,-1)->(0,-1) through the boundary vertex (0,-1). `split_coincident_runs_at_vertices` only cut a run at face vertices when the WHOLE run lay on one boundary edge, so this partly overlapping run was imprinted as a duplicate chord over a boundary edge and the arrangement walk re-entered itself (`🧭️arrangement/🦀️.rs:240`).
- So no slit-edge dissolve or collinear-vertex cleanup in `🧵️stitch-and-cleanup` was needed or made.

## Fix
`🖇️imprint-face-pairs/🦀️.rs`: new `run_overlaps_boundary` (at least 2 of 17 samples on one boundary edge); `split_coincident_runs_at_vertices` now also cuts a straight (Line) run at face vertices when it overlaps a boundary edge partly. Curved runs keep the old rule (a first version without the Line restriction made tangent cylinder/box matrix cases time out instead of failing fast).

## Source cap (4061/4000) - already carved by a peer
When I looked, the boolean crate had been split: `🧭️arrangement` (with `📌️clip-endpoint-snapping`) is its own crate `semio-framework-3d-brep-boolean-arrangement` (workspace member + dependency in `🧰️framework/Cargo.toml`, dependency in the boolean crate manifest, `Pending`/`unwrap_to`/`EdgeSplit` re-exported). I made no second carve, since it would have collided. `repo limits` on the boolean folder (admit.sh, 1536 MB): "nothing near or over" (22 files, 4 compile units).

## Counts (final code, one admitted compile through rust-native.sh, log `🗑️generated/slit-10.log`)
- `semio-framework-3d-brep-boolean-unit-tests --lib`: 23 passed, 0 failed (includes the 10-case slit-union fixture test; before the fix 8 of 10 passed).
- `semio-framework-3d-brep-boolean --lib` with the matrix skipped: 7 passed, 1 filtered; arrangement crate: 0 tests.
- Differential matrix (`boolean_differential_matrix_matches_manifold_oracle`, 258 cases): NOT finished for the final code. A run with the first version of my change (no Line restriction) failed 16 of 258; baseline (old code) on the subset stacked/tangent/cone-cylinder/sphere-cone failed 10 of 36 with the same stacked and cone causes (pre-existing); tangent cases failed fast there but timed out with the first version, which is why the Line restriction was added. Not compared on old code: sphere-cylinder-offset x3 and torus-box-offset-x-cut timeouts. A final-code run (`KB1_THREADS=2`, 3000 MB) is queued behind the heavy lock, log `🗑️generated/slit-11.log`; at the time of writing it had not started, so the matrix is unverified for the final code.
- brepjs/OCCT counterpart for the fixture not written.

## Files changed
- `🧰️framework/🔨️modules/🧊️3d/📐️brep/🛠️operations/🔀️boolean/🖇️imprint-face-pairs/🦀️.rs` (run_overlaps_boundary, Line-only overlap cut)
- `.../🔀️boolean/🧪️tests/🔬️unit/🦀️.rs` (new test), `.../🧪️tests/🧫️fixtures/slit-union/🔣️.json` (new)
- `$T/gen-slit-fixture.py` (new, fixture oracle)

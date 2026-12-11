# Point Pick Bounds

A point query previously started a painted contour query on every visible unlocked path before reaching the frontmost hit or exhausting the scene. The prepared geometry already records the bounds of the resolved fill and stroke. Both implementations now reject a point outside those bounds expanded by its tolerance and the same coordinate-relative floating-point slack used by edge picking. Missing bounds retain the full query; path precision remains checked before the rejection. Point hits inside the expansion still use the exact contour query.

The shared affine-scene fixture adds a distant miss and a tolerance hit at the painted boundary. Its TypeScript test compares the miss with Three.js Box2 and executes the former per-region contour scan as a reference. On that small real prepared scene the old traversal performs 11 work units versus 4 after the change; the saved work grows with the contour edges of each excluded path. This is a work count, not a latency or production-scale benchmark.

The TypeScript query suite passed all 9 tests with 23,101 assertions via the pinned Bun runner. The repo test-file snapshot of the earlier test revision passed all 9 and verified its 67 source inputs unchanged. Rust suite verification is pending.

A separate deterministic 25×25 grid of 625 prepared rectangular paths compares the full former per-region scan, the optimized job, and independent Three.js Box2 picks. The miss used 5,002 versus 627 work units; a hit at the first (backmost) shape used 5,001 versus 633; and a hit at the central shape used 2,505 versus 321. Results and shape indices agreed. The reproducible driver is `point-pick-grid-dec10.ts`.

During this measurement the shared replica overwrote both query source edits; they were reapplied, and the benchmark was repeated against the restored implementation.

After the missing consent-stall export was restored, the exact `repo test-rust` retry (run `20261210T032229214Z-35931-ljb6ay`) terminated exit 1 before test discovery: Cargo could not describe workspace targets because the installed repo binary's capacity-policy contract was stale; reinstall was already in progress. A fresh exact-input Rust test remains outstanding.

The 625-shape grid is now specified in the shared query fixture (dimensions, spacing, size, query points, expected indices, and per-query broad-phase work ceilings). Both language suites construct the same scene from the existing affine-path fixture. The TypeScript suite checks the expected indices independently with Three.js Box2 and exercises grants 1 and 4096: 10 tests passed with 23,116 assertions. The corresponding Rust case was added but has not been run; no new native build was started.

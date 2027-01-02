# 3D merged chunk bounds after deletion

In the 189-path review 29d65738242d2a1dd2f32050b1cc8a327c92fabe115c0fa4335b2f38cf660520, the selected merged chunk source is unchanged from frozen 1625 (3954d329436853645af37de0da9264e5831e093bb9c221727670f750810b92e3). It removes a deleted slot from its box table but does not refresh its surviving geometry bounding box or sphere. The exact World fit entry uses Three.js Box3.setFromObject on the instances group.

Run 20270101T153127552Z-72378-00pxqo source-executed the class with Three.js on three boxes. After deleting the box at x=100, the retained group maximum remained 101 rather than the independent two-box maximum 3. This is a deterministic class/Three.js witness, not a mounted BIM browser run.

The isolated four-path review bim-world-merged-fit-stage-v2/review.json SHA cb37fc888fdd876e5f730468746ddb7cdf9d193dcab5f46e8f5091cbd3b04880 has the exact 189 parent. It marks touched bounds across release, refit and placement, removes retired chunks from the dirty set, and rebinds each surviving dirty chunk once before sync returns. No new all-chunk scan is added.

Run 20270101T153636058Z-943-o481wu passed 32 assertions using the source-extracted class, schema-backed neutral cases, and Three.js independent bounds and frustum. It covers removing and moving an extremum, no-change, immediate Fit before fill, and compaction of one chunk after an earlier survivor was retained and became empty. The retained suite now includes those cases; it has not been run on an issued overlay. Syntax and exact ancestry checks passed during review generation. No native build, mounted browser, or selected source was changed.

# Live Nest3D display metadata continuity

The session formerly treated every stock record change as a solver problem change, even though labels, materials and part color are never used by the spatial problem compiler. During setup, editing any of them restarted preparation; during search, it rebuilt the solver lanes and discarded live search progress.

Problem identity now compares all authored solver inputs and ignores only part label/material/color and target label/material. Exhaustive struct patterns make future authored fields require an explicit classification. Existing linked-child owner checks and every rule, geometry, quantity and physical field remain part of the decision.

The language-neutral fixture lists every authored field; the standalone compiles the actual comparison helpers and checks each field against an independently queried SQLite classification. It passed. A native session test covers continuing one preparation unit after display changes and restarting after a mass change; it has not been run as part of a workspace build. The host source reader reports the split run at 152993 bytes / 3066 active lines, under both limits.

An explicit audit found the core problem and interchange symbols used across the new crate boundary are public, and the scene exports have no crate-restricted declarations. Compiler-backed verification remains outstanding because the managed build is busy and no cached Rust artifacts are available. The managed frozen lock retry is still queued; its earlier failure was traced to three version-qualified syn references.

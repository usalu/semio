# Preview-seeded fill and stock controls

Both Fill Remaining commands use committed placements as fixed constraints. A revision-matched best-so-far result from the active run supplies optional poses for waiting copies. Each solver admits those suggestions against the fixed layout and excludes reserved stock. A drag preview cannot become a fill suggestion. Publication is one guarded copy-state mutation that preserves existing poses, pins and reservations.

Nest2D now edits left, right, top and bottom stock margins independently, including asymmetric stock already in a document. Nest3D displays the active Loading Step in the inspector.

## Verification

The two focused harnesses exercised the current helper bodies with the real Rust solver libraries. They verified compatible suggestion retention, existing placement preservation and reservation exclusion. The spatial fixture also verified that a colliding suggestion does not become an addition. SQLite confirmed the preview and four margin expectations independently. Parsing passed for twelve editor modules and tests, and diff whitespace checks passed.

Native editor tests were refused before execution with 5.9 GiB free against the managed 8 GiB disk floor. The Pages worktree was clean during this pass. A fresh native and browser build and mounted editor verification are outstanding.

Fill Remaining still runs synchronously. The current mutation checks the state of changed copies and affected inventory sources. An asynchronous fill must carry exact source and child revision checks through completion and expose progress and cancellation. The current preview is a seed under the committed layout, so a solver-only move of a committed copy does not become authored through this command.

# Storage Existing Selection

The partition selection test imported two removed opening helpers and asserted an obsolete opening path. It now tests the current physical backend selector and checks that the current partition opener retains its lease before invoking either platform opening path. The neutral matrix covers an absent anchor, explicit selection, mismatch and retirement reuse, both-anchor explicit choices, symlinks and hard links. SQLite independently calculates expected selections.

The initial focused run reproduced a hard-linked `fixed.dir` being selected as a directory partition. Directory anchor validation and mounted-image retirement already require a single physical link. `nativeStorageAnchorsV1` now rejects hard-linked backing files before dispatching to an owner; selecting between two separate ordinary anchors continues to follow the current explicit backend rule.

The migrated test and scoped selection test passed through `repo capacity run`: four tests and 32 assertions. The obsolete backend failure fixture was removed with its removed-API test.

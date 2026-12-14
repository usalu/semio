# Historical Basement East South IFC Oracle

IfcOpenShell 0.8.4.post1 passed the pinned authored House snapshot and both pinned historical IFC captures in run `20261212T173315177Z-49122-f7uc1x`. The bytewise sorted authored key `w-b-east-1` is ordinal 5; this establishes the source ordering, not a fresh runtime export.

Both captures independently yielded the exact #613–624 path: the profile uses point IDs `[613, 584, 594, 614, 613]` with their pinned coordinates; the axis reuses `[497, 604]`; extrusion reuses origin placement #2 and direction #522; the wall uses placement #617 and its authored tag and GUID; material usage #624 reuses layer set #265 at offset 0.185. The fixture also checks the actual curve, profile, representations, definition and source layer/height data.

For each capture, eight independent in-memory mutations were rejected: reordered profile, equal-coordinate replacement of a reused profile point, changed contour coordinate, reordered axis, equal-coordinate replacement of a reused axis point, changed direction, changed placement and changed material offset. Neither capture was modified.

The language-neutral vectors SHA-256 is `bc260ff2793367f309b72d423abcbcce785930769a8c4ba4760cea9afd7ee63b` and the oracle script SHA-256 is `394c874822dac167b6c23f20b23036e20808bda720b3d003a8420dcb4882377f`. This checks historical captured artifacts and their selected source cut; it does not compile, execute, or establish same-cut provenance for the staged writer.

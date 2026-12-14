# IFC4 roof authoring frontier

The IfcOpenShell oracle [verify-roof-authoring-frontier.py](verify-roof-authoring-frontier.py) passes both retained Family House exports and compares the parsed JSON with the current authored snapshot.

| Rows | Product | Authoring properties |
| --- | --- | --- |
| 5359–5362 | rf-bay, IfcRoof #1959 | Roof JSON, DerivedRows = Pset_RoofCommon.ThermalTransmittance |
| 5363–5365 | rf-main, IfcRoof #1979 | Roof JSON |

Both roof phases are New. The bay has no authored roof thermal override. The main roof explicitly authors Pset_RoofCommon.ThermalTransmittance = 0.12, so warm derive suppresses the thermal marker independently of whether that roof has an energy surface. Subsequent rows 5366–5368 describe the raked ceiling.

The private staged roof writer and source-scoped override and thermal-stack cursors passed native source-extension staging verification in run 20261213T150659806Z-83372-dokdr3. The writer copies the authoring text incrementally and authenticates a completed JSON row one byte per funded turn. It requires a source-scoped exact JSON lender and a real warm roof-surface witness; neither has been implemented or exercised here. Existing ArtifactCanonicalJsonTreeCursor owns a retained source projection, whereas the currently supplied SnapshotRead is borrowed and its source-admission API consumes the read. A production integration must provide matching issued projection custody or a bounded source-revalidated tree traversal, and must verify byte-for-byte equality to warm record serialization. No Rust compilation or paid fixture execution has occurred.

A private OriginalRoofJson cursor now revisits the live source roof through the schema's CanonicalJsonTree, using a fixed twelve-frame ordinal traversal and the framework scalar and escaping routines. It retains a paid String and rechecks the read lease, revision, generation and source parent every turn. A separate exact two-roof fixture compares the complete strings to the IfcOpenShell-derived language-neutral roof-authoring-json.vectors.json. The roof adapter returns pending when the source has no authored override and no concrete positive roof-surface witness.

The full six-stage roof suffix and JSON fixture passed source-extension staging verification in run 20261213T151415535Z-86109-e8bxxy (7 files parsed). No compiler or funded execution checked the new cursor. In particular its fixed 48-plus-depth work quote and exact equality with the warm serializer still require execution; the bay roof's actual positive warm roof surface remains unproved.

On both retained captures, the upper 1.03 room minus the sole attic 2.01 room is one hole-free polygon of area 1.4395871788 m². Its mid-height two-crossing sample is world (16.1975, 11.5), corresponding to local (10.1975, 2.5). The independent IfcOpenShell/Shapely check verify-bay-roof-surface.py finds this outside the attic slab footprint and inside the bay roof layer footprint. It is an independent geometric check, not an execution of the warm source algorithm.

The private bay suffix on canonical 1525 is 🗑️generated/bay-roof-suffix-1525.json; native source-extension staging verification passed in run 20261213T152540672Z-89354-teygto with 18 parsed files and four pre-existing live drift paths. The bounded proof reconstructs the warm room difference, midpoint sample, nearest upper storey and sole upper-space census, excludes straight competing slab and roof footprints to the left, and evaluates the three-edge target roof with the warm bulge-segment winding and boundary rules. It then borrows the scoped result and thermal stack to authorize the bay marker. The private fixture asserts rows 5359–5365 and the source sample. Rust type checking, funded progress and execution are still outstanding.

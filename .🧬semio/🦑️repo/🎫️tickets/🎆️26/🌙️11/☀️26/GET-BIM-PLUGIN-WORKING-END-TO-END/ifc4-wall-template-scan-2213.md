# IFC4 Wall Template Scan

The staged source compares each authored template name against Semio_Authoring and Pset_WallCommon one byte per funded turn. It retains the comparison state in the original layered-type cursor, preserves the existing 256-byte limit and rejects an authored Semio_Authoring template. Completed comparisons advance and reset in a separate retained-item turn.

The isolated Rust scanner test passed under simulated one-item, 64-work turns with denial, cancellation, near-matches and the 256-byte boundary. Independent IfcOpenShell inspection of both pinned House captures found eight templates, one Pset_WallCommon at index 6 and no Semio_Authoring. The combined source overlay parsed successfully; the full crate and paid fixture were not run.

The follow-on paid source method now uses RetainedOrderedMap fixed-page get_index with a constant two-unit charge; its index lookup is constant-time rather than the separate AVL rank operation previously assumed. The keyed property-map lookup remains separate: it uses binary search with whole-key comparisons and needs a bounded keyed reader.


The isolated `verify-paid-template-index.mjs` test used the actual staged snapshot method and live RetainedOrderedMap get_index with small stubs. It covered ordinals through 999, page boundaries, denial, invalid input and cancellation. The combined three-stage overlay passed source verification; no repository compilation or runtime fixture was performed.

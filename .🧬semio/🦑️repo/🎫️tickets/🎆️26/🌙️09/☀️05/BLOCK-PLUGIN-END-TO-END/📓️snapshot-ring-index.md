# Snapshot ring index

The snapshot bridge now indexes first-occurrence loop IDs and groups coedges by loop in authored order. It pairs resolved ring IDs with the ordered face IDs returned by native construction and indexes equal pcurves by native edge within each face. Unresolved rings are excluded before the native/authored ring zip.

The JSON fixture and Rust test cover missing outer rings, interleaved authored coedges, repeated-edge seams, per-face isolation, and ordered parameter ranges. The fixture is parsed with serde_json. The independent JavaScript reference compares indexed grouping with filtering at 10, 100, and 1000 entries and checks the Rust source for the intended indexes. It passed.

For F faces, R referenced rings and C coedges, the former face and coedge lookup passes examined up to F² and R × C records; the new grouping examines F + R + C records for those lookups, aside from hash collisions. Pcurve comparisons are restricted to curves on the same face and edge. This is an operation-count argument, not a native timing benchmark.

The targeted native test was submitted through repo test-rust; its result is pending capacity.

# Retained Layout story capacity

The fixed 1,024-story index refused an editable Layout that Tender itself generated. A priced 160-position Tender produces 1,610 unique stories in a native Layout payload that fits the existing 2 MiB file limit. The regression reproduces the old refusal in `20261229T184103285Z-64903-nq53zj`.

The cursor now uses caller-owned, extent-sized slots, with the smallest power-of-two table that keeps occupancy at or below half. It binds both the original story source and backing identity. It clears reused slots one funded advance at a time and performs no allocation itself. It preserves uniqueness checks for hash collisions, per-turn cancellation and source substitution refusal. The native caller must fund and retire the backing independently from the fixed cursor frame.

All 54 feature-enabled Tender tests passed after the repair in `20261229T184325237Z-70874-241njo`. The neutral 160-position vector also matched the independent reference Layout writer, SQLite's uniqueness constraint and the 4,096-slot capacity oracle in `20261229T184325240Z-70873-zo3sxq`. This is a preparatory retained-import primitive. The current native Tender PDF file action is not mounted, and the standalone editable Layout reader retains its existing behavior.

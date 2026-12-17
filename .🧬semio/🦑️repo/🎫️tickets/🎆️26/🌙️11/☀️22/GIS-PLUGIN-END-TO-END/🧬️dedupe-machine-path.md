# Deduplication Machine Path

The scoped deduplication command constructed the partition and reader paths with a direct workspace join, ignoring the machine-state relocation. Both paths now use the existing machine-state resolver; the shared directory reader and deduplication safeguards remain in place. The command operates on the state declared for that invocation and does not search unrelated private stores.

A focused SQLite path oracle confirmed that a GIS state declaration resolves the dependencies target to `.gis-current/b/d/m/j`, while an absent declaration retains the checkout default. No deduplication was run.

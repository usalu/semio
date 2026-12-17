# Palette Hit Identity Fix

The observed physical click combined a published row rectangle with a newly filtered row at the same numeric index. The palette now carries the painted stable item ID in each row hit, matches accessibility geometry by index and stable ID, and validates that identity against the current result before physical activation. A stale hit is consumed without dispatch. Search and Find share this check.

The resumable palette painter now owns one bounded plan for the duration of a paint walk. It moves the plan through its cursor and drops it when the walk ends or the cursor is dropped. This keeps the painted row and its hit identity from being recomputed from different live queries between paint steps.

The shell shortcuts test contains a physical stale-row click regression and a fresh-row click, driven by `🧫️palette-hit.json`. The independent SQLite identity oracle `palette-hit-oracle.py` returned `[false, true]` for stale and matching identities. This oracle validates the identity predicate, not rendering or pointer dispatch. Managed Rust compilation and the production WGPU transfer still need the root task to verify the current source cut.

Accessibility currently derives its option list and text from live results at acknowledgment. A current option receives no geometry if the candidate hit names a different item. Accessibility activation uses the stable option ID and existing accessibility generation validation.

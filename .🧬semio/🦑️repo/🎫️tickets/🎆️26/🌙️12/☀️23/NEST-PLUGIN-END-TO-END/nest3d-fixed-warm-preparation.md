# Spatial fixed warm preparation

The production 3D Fill work marks every committed placement pinned before handing it to `SpatialNesterPreparation`. Previously, after visiting each warm row, preparation built a second set of every fixed identity and checked all bodies in the `prune` fixed-only fast path, then built a third set for lane filtering. This was an uninterrupted O(n log n) setup pass for the normal no-suggestions Fill path.

Preparation now adds each unique fixed identity to its started set during its existing per-row step. When no free warm bodies were drained, the start list contains only those fixed bodies, so it can bypass the same fixed-only prune and final set collection. Mixed fixed/free setup still uses the original prune and rebuilds the final started set after judging, preserving collision and volume decisions. Duplicate identities retain first-occurrence behavior.

The existing actual-engine standalone fixture now exercises overlapping pinned bodies and a duplicate identity, compares the retained copy order to an independent SQLite grouping reference, checks one-step resumption and direct/stepped encoded-state parity, and continues to cover mixed warm bodies, reservations, mesh fitting and stale source. The private native fixture also checks that the fixed index is built before warm ordering finishes. The focused standalone passed; no workspace test was launched.

Only fixed-row indexing and its redundant fixed-only final pass are addressed. Problem validation/model construction, warm input copying, lane construction and sorting, mixed warm pruning, final publication, resource retirement, and the active mutating-lane ownership problem remain synchronous or unresolved.

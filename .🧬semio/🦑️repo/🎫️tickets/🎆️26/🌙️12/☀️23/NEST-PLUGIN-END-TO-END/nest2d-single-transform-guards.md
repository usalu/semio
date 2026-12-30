# 2D single-copy transform guards

Move, nudge, rotate and mirror now convert a one-row planar MovePlacements result into the existing guarded ChangePlacement against the authored head. A solver-only preview copy expects absence; an authored copy expects its exact old row. A peer placement or move therefore makes the stale operation refuse instead of overwriting it. The displayed pose remains the source of the new transform.

The fixture-backed dispatch test covers authored and solver-only copies with a conflicting peer. A JavaScript fixture check confirmed the instance and pose assumptions. The native test and live solver/Store path were not run while the shared native lane was in use.

Grouped MovePlacements remains a single unguarded operation: it preserves grouped application but can still overwrite a peer. Multi-row pin/unpin emits separate guarded leaves and may partially succeed under a concurrent conflict. A schema-first atomic guarded batch with bounded inverse is still required; this change does not claim grouped multiuser safety.

Grouped transforms and pin/unpin were subsequently migrated to a guarded atomic batch; see nest2d-guarded-batch.md.

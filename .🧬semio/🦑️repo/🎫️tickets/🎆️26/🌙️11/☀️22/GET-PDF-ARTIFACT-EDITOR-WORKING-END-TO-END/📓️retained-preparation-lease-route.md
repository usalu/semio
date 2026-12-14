# Retained Preparation Lease Route

The retained preparation path enters the source cut and short overlay first, then calls withRepositoryCargoPreparationV1, which opens the compiler store. An existing withRetainedRepositoryCompilerStoreV1 capability can reuse a live store scoped by invocation, workspace and mode, with reservation rechecks. However, the retained overlay owner creates its own issued resource-control root internally rather than accepting an outer retained store control, and the preparation owner constructs further requested controls before store lookup.

Moving compiler custody ahead of the overlay therefore requires a proved control ancestry and cleanup ordering across the cut, overlay and compiler owners; it is not an existing drop-in store argument. The active retry can reach this path. No source, policy, process or lease was changed.

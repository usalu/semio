# Occupied Formula Paste

Ordinary formula and literal targets use `ReplaceCells`, preserving whole XML nodes as inverse and using the existing single recalculation pass. Formulas with attributes or non-text children are rejected from the batch; array overlap remains independently validated and unsupported chunks fall back to scalar planning. Identical expressions remain untouched.

A neutral JSON fixture covers mixed replacement and dependent caches. Clipboard tests cover native relative and absolute relocation, serialized calamine values and formulas, exact undo and redo, unchanged formulas, and special-formula fallback. Existing array clipboard tests cover array boundaries. Independent Office recalculation has not been run.

A separate mounted workload replaces 64 occupied formula cells, checks the planned batch and cached dependent through calamine, and exercises undo, redo, and archive reopen. The native clipboard test run is waiting for the shared Cargo artifact lock; the mounted workload has not yet been run.

The openpyxl translation oracle in `formula-paste-oracle.py` passed using the managed offline uv environment.


The current native mounted law passed. The registered paste replaced 64 occupied formulas as a typed batch, recalculated the dependent cells, and preserved exact undo and redo before and after archive reopen. The whole law took 12.80 seconds with concurrent builds. This is the full fixture duration, including all verification and history actions.

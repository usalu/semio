# Live interaction and loading projection

- The spatial renderer now builds one visible projection for geometry, camera defaults, and the selection lane. The transform gizmo follows the displayed waiting-copy pose during a solver hold. It stays hidden if the selected copy is outside the visible loading step. Mixed waiting and placed selections keep the pivot on the placed copies. The extracted movement and pivot code passed the independent fixture. A native test uses the scene producer and checks the emitted selection lane.
- Saved spatial loading playback now borrows the same captured parts and targets as the report when computing the engine sequence. A linked tetrahedral target fixture distinguishes delivery order from the floor-order fallback. The independent Python check confirmed containment, disjoint vertical paths, and distinct orderings. Native execution of the loading algorithm is still pending.
- The spatial bounds path validates inline vertex and index slices without cloning them and borrows mesh positions during body projection. The extracted Rust buffer validator passed the independent fixture for valid, out-of-range, truncated, and nonfinite inputs.
- Planar rotation gestures feed current held poses into the active solver and make a guarded placement commit on release. The transient rotation handle follows a translated selection. See [retained turn](nest2d-live-turn.md) and [drag handle](nest2d-drag-handle.md).
- Spatial primitive dimensions use a shape-only precondition, so a concurrent metadata change is preserved while a stale shape edit is refused. See [dimension guards](spatial-primitive-dimension-guard.md).

## Native and browser delivery

The same managed workspace release session, 99992, remained live. It refreshed affected Cargo workspace membership and locks, synchronized preparation and the schema catalog, and retired an old source snapshot during its current release attempt. A compilation receipt and mounted acceptance are still pending. Native testing remains gated until there is sufficient storage or an eligible executor. The Pages checkout remains clean.

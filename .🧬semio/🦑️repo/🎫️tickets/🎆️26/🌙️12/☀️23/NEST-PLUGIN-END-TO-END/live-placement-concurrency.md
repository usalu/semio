# Live placement concurrency and waiting stock

## Planar editing

Drag release and pin commands publish guarded changes against the placement read for each commit. Drag overlays inherit a newly saved pin state while the gesture is held. An explicit pin-on-drop setting still applies when the gesture ends. The solver overlay uses authored poses for pinned copies, ignores stale preview pin flags, and avoids painting a duplicate dashed outline on an authored pin. Both Transform and Measure declare the Presence lane they use to clear held keys when switching tools.

The Rust harness exercised the actual placement guard and pin reconciliation against pinned and unpinned peer updates from a JSON fixture. SQLite independently reproduced guarded acceptance and rejection. The preview harness passed against stale pins, and the exact-copy harness passed. The tool lane source check confirmed both declared contracts match the reducer. The full command and runtime tests still need a native build.

## Spatial editing

Staged 3D drag commits verify that the copy is still unplaced, based on the frozen gesture origin. Pinning a solver-preview copy uses the same conditional placement operation. The inverse also checks the authored placement, which protects a peer edit made before undo. [Spatial placement checks](3d-placement-guard.md).

## Waiting stock

The artifact tree computes requested waiting rows from sorted exclusions and preserves copy IDs and order. The independent catalogue check passed for the first and final pages of a 100,000-copy stock. The framework selection topology still eagerly enumerates the waiting IDs. [Projection details](planar-waiting-projection.md).

## Release

At the last poll the native compiler had spent over one hour waiting for memory admission. The disk reserve still prevents creating a new release. The Pages checkout holds the previous verified release. [Release capacity audit](release-storage-admission-followup.md).

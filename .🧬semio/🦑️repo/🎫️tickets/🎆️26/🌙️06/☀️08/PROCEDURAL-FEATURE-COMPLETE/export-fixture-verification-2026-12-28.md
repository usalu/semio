# 3D export fixture verification

The bounded Bun run passed 11 tests (82 assertions): multi-solid fixture, document export channels, direct preview export, mesh provenance, B-rep interchange third-party fixtures and geometry capability ownership. No concrete failure was observed; no production code was changed.

The direct-export fixture uses an independent relational JSON oracle. Three.js independently reads the authored STL and OBJ cube fixtures and computes the multi-solid fixture volume. The multi-solid Bun fixture validates expected input geometry, not an actual STEP export. Likewise, the STL binary length and STEP face-count checks validate fixture expectations rather than serialized runtime output.

Actual B-rep export/import round trips and compound STEP coverage live in the Rust B-rep interchange unit tests, including two-solid export/import and localized failure cases. They were not run in this investigation because a concurrent native compiler run was active. Passing the Bun fixture checks does not establish that the native exporter succeeds; the Rust owner tests remain necessary to establish that result.

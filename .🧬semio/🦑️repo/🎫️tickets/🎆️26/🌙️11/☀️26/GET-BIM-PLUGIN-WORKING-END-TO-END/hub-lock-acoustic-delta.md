# Hub Cargo.lock delta: acoustic packages

Read-only point-in-time comparison of `🌎️hub/Cargo.lock` in physical active mirror `~/.l/3f08/pool-1` (SHA-256 `45a2aa461b1617cfb680d10d517d0d4218cf73dc862dc1e462324d1f5cf76888`) against current workspace (`560f820b5b421ceee3ecefd93f7997018695bf72c148279d45e2c88d28995c15`). The package-block parser keyed name, version and source and compared full blocks and dependency arrays.

There are 5,293 old and 5,295 current package blocks. Two local packages were added, none removed, and every common package block is byte-identical.

- `semio-acoustic-simulation 0.1.0`: no lockfile dependencies.
- `semio-hub-acoustic-component 0.1.0`: four edges to `semio-acoustic-simulation`, `semio-framework`, `semio-framework-pack-json`, and `semio-plugin`.

The sole other textual difference is the ordering of two unchanged adjacent blocks: `semio-plugin-decl-media-ingress` and `semio-plugin-decl-media-export-retirement` exchange positions. Neither package content nor its dependency list changes.

The current Hub workspace manifest includes `🧩️compositions/🔊️acoustic/🧩️component/📦️packages/🦀️rust`. Its component manifest declares exactly those four direct dependencies, including a path to the simulation package; the simulation manifest declares package version 0.1.0 and a `serde_json` dev-dependency. Cargo.lock has no dependency edge for that simulation package in this Hub resolution; this comparison does not prove whether its separate-workspace dev dependency should be included by a fresh resolver. The Hub workspace, component and simulation manifests are byte-identical in the mirror and current workspace, with SHA-256 respectively `f2855a862a063a8d739106562b3b76c8451e78589e1af42f649269279144d5fd`, `f524920c7085f086d1d96dde58df0d9b386a712b4601e22667e2d630ef25ebed`, and `5bb2d0196ef9b8ddc9d70258738140497cd2689b70d268a4c96d6d53f524a7cb`.

The mirror already contains these manifests despite its older lockfile. This inventory does not establish a successful Cargo resolution or build, and the mirror may change concurrently. No locks, stages or source files were changed.

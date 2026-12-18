# Plugin Crate Root Ownership

The crate-root scan found four plugin packages whose library path points directly to a source file beginning with `use super::*`. The process3d store preparation, raster store preparation, and raster action bridge are also included as modules by their editor roots. Their imports and `pub(super)` declarations rely on the enclosing editor namespace; a root-level replacement does not establish those dependencies or visibility.

Generation2d differs: its editor imports the standalone store-preparation package, but that package still points at a source file relying on its parent namespace. Correcting it requires identifying and importing its actual dependencies, exposing its factories, and verifying the resulting package and editor together. Reexporting from the editor would create a dependency cycle.

No source or verifier changes were made. These packages require an ownership refactor and focused build validation; they should not be treated as valid standalone roots merely by suppressing the scan. No builds were started during gateway staging.

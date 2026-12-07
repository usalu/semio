# Raster Command and Window Boundaries

`paintStroke` and `fillRegion` publish artifact edits and are app commands alongside other pixel edits. Camera and zoom are view actions declared by both window kinds; composite viewport measurement is a composite-window view action. The existing pixel selection worker supports `all`, `none`, and `invert`; `fillSelection` already supports mask targets.

The wire laws assert the pixel-edit fixture tools are app commands and camera actions belong to each window. `repo test-file` could not identify Cargo test targets for the included Rust test modules; the Raster project check was started separately. Crop-to-selection was handed to the app-tools contributor for bounded selection traversal.

Inspection exposes all, none, invert, and mask from selection. Semantic selection requests carry layer, target, and method; the retained source worker determines intrinsic geometry. Native fixture-based tests cover the controls and worker against an image-library oracle. The project check timed out at the repo MCP deadline; the new tests have not been verified. Camera and viewport declarations are window actions, but their storage is still application config: exact-instance WindowConfigOwner migration remains outstanding.

A Composite window configuration owner foundation and neutral schema now define a viewport and selection merge. App owner registration, addressed camera mutations, rendering, and Navigator configuration remain to be integrated; the owner is unverified pending project checks.

Composite and Navigator have separately addressed config owners. Navigator links the focused Composite, otherwise its base instance or stable first split; render staging captures that peer snapshot through an opt-in ArtifactApp hook. Window camera projection and a separate camera-initialized flag preserve the untouched Navigator fit behavior. Retained camera routing is owned by the app-tools contributor. Native schema/owner and deterministic link fixtures were added; project checks are still running and a complete mounted multi-window integration check remains needed.

Removed shared session camera and viewport fields, mutations and schemas; direct camera/viewport commands refuse outside the retained window route. Added a mounted test for independent split and Navigator cameras plus linked Composite projection. Rust modes test was cancelled after eight minutes in workspace selection because its source snapshot was stale; fresh guest checks and TypeScript checks remain pending.

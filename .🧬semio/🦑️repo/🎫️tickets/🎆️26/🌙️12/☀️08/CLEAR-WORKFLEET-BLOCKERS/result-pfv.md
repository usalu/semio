# Lane PFV result (12/12 ~04:50)

Method: `SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype -- check --keep-going [--tests] -p <crate>` for root-workspace crates; plugin artifacts are standalone workspaces, so `--workspace --manifest-path <artifact>/Cargo.toml`. Logs under the session scratchpad (`.../scratchpad/pfv/`), not kept in the ticket.

## Status

| target | LIB check | `--tests` check |
|---|---|---|
| semio-renderer-wgpu-frame-job, semio-plugin-tests-05-3, -17, -19, semio-os-run, semio-os-mcp, semio-os-mcp-tools-gateway (root workspace, one batch) | green | green (exit 0 at 01:5x, after fixes below) |
| fem 3d (workspace) | green | red: was 1 error (`Box::new` around `Fem3dModelWindowConfigPatch::replacing`), fixed, NOT re-run |
| fem 2d (workspace) | green | red: `FemPlaybackClock` lacks ToValue/FromValue in `...windows/📊️results/🫧️transient/🧬️schema` (derive on a struct holding it), `semio_framework_async_macros` unresolved in result-commands lib test, `merge_carrier` arg type (fixed, not re-run) |
| flow (workspace) | green | red: flow-command-retirement-tests, editor-leaves, editor-publication, editor-retained, flow-mutations tests: `close_original_retained_step` missing, 2-arg method calls with 1 arg, `!` on `Result<(bool,RetainedCloneProgress),JsonBorrowError>` (tests not migrated to the original-retained API) |
| wfc 2d | green | not run to a verdict: infra abort `Custody(Kind(WouldBlock))` in the run; earlier pass (00:2x) showed pin-slot/tests drift: `commands` fn and `windows::graph::action` import missing, 7-vs-6 arg call |
| wfc 3d | green | earlier pass: set-slot-positions + wfc-3d-tests drift (same shape as wfc 2d), not re-run |
| wfc bitmap | green (after adding the missing `semio-os-kernel` dependency to the fill tool crate) | green |
| shooting, gis (gismap), writer | green | not run |
| generation3d | red: `semio-s-artifact-stdio-gltf` `ArtifactExecutable::from_function_pointer` missing; a peer switched that line to `ArtifactExecutable::named` at 22:40 (not mine), not re-run | not run |
| animate (presentation) | red: `PresentationMutation: DslOwnedReceivingVariants` missing (persisted-op wire wants original-ordinal receiving; needs `DslOwnedReceiving` + `NativeReceive` on the enum AND on all 8 mutation records, 171 errors when tried; reverted my probe) | not run |
| draw (drawing) | red: scene `🔍️trace` imports `crate::raster::{PagedRasterLease, validate_paged_raster}` (defined nowhere) and `📋️prepare` passes `Arc<PagedRaster>` where scene raster takes `Arc<RasterImage>`: unfinished PagedRaster migration of the scene pipeline | not run |

## Fixes made
- `✍️editor/📐️viewport-and-settings-json`, os `🎚️config` `📥️admit-local-document`, `📎️attach-local-folder`, and `test-app-mutations/📝️change-test-config`: serde/value attribute parity (`deny_unknown_fields`, `default`, `rename_all` declared on both, as the derive check demands). (The editor file was once reverted by a stale copy and re-applied.)
- `value/♻️retirement`: restored `PagedListRetirement::from_plain_pages` (pixels uses it); added `record::COLD_RUN_STEPS` and `record::grant_after` that a peer's cold-run code referenced but never defined.
- `manifest/🖼️view-model`: `ViewModel::is_window_projection_of` / `is_panel_projection_of` (clone-and-compare, used by the view-cache work); `reactor/🪟️surfaces`: `SurfaceContexts::displace_arc`, reused by take/put view cache.
- wfc bitmap fill tool Cargo.toml: `semio-os-kernel` dependency.
- draw scene raster: wrapped images in `RasterSourceLease::Contiguous` (affine input and compositor table) (still red, see above).
- `mcp/🖥️ui` quick test: `const` fixture text became a fn; `mcp/💬️prompts`: `PromptDefinition` made `pub(crate)` (test used the pub(crate) const).
- tests-19 camera-owner fixture: `OriginalArtifactPackReceiving` for the config, `ArtifactOperationTargets` + `NativeReceive` for the mutation.
- fem 3d model-window test `Box::new` removed; fem 2d results-window test `payload.as_str()`.

## Not done
- Re-runs after the last small fixes (fem 3d, fem 2d), plus `--tests` for wfc 2d/3d, shooting, gis, writer, generation3d.
- Flow test migration, fem 2d FemPlaybackClock derive, animate original-receiving migration, draw PagedRaster scene migration: each needs an owner (all are multi-crate API migrations by the framework/DSL peers).
- Disk was briefly full at 01:2x (No space left on device) which fails builds spuriously.

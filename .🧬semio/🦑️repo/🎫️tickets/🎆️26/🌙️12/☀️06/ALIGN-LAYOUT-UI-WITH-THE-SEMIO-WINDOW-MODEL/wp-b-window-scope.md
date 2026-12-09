# WP-B: Window Utilities, Options and Actions

Status: implemented, NOT compiled (latest attempt at the end of this pass, snapshot 823f22ce34ad, still fails in the repo tool with the same `routing/ts` import refusal from `~/.l/3f08/s/repo-4`). Every `repo cargo ... check` (also via the repo MCP `cargo` tool) failed in the repo tool itself with `Uncaptured implementation import refused: ../../../routing/ts` (tool environment, identical for agents A and C). No Rust or TS test was run.

## What changed (EDITOR = layout editor subset)
- `pan` utility (`windows/pan`): key "h", Utilities, `allows_actions_while_active`, cursor grab; emits the host token `transformMove` as a meta layer (both hosts already pan on primary drag then); Blueprint and Preview list it.
- Window config owners: `layout_window_config!` macro generates state, patch, mutation, codecs and owner per kind. Blueprint gains `showGuides`, `showMargins`, `showInheritedFrames` (default true). Preview has its own owner and kind id (`16 preview/config`, active page and camera) plus schema twins (json, graphql, proto, ts) and a schema-index entry `layout.preview-windowconfig`.
- `LayoutWindowSet` and `addressed_set` write only the addressed window (faults: `layout-window-required/stale/kind-required/option-unsupported`).
- Options: `blueprint/options` returns a toggle group (EN/DE); `setWindowOption` command; engine `CanvasChrome` threaded through `display_list_to_host_layers`, render-work backdrop rows and inherited dashes.
- Actions: `setActivePage`, `setCamera`, new `zoomToPage` (shift+1), `zoomToSelection` (shift+2); validated, instant, window-scoped; appended to `LayoutCommand`, args bridge, manifest, publication contracts.
- `addPage` and `canvasDrop` no longer write `activePageId`.

## Framing (host-side fit, no viewport guess)
- Blueprint and Preview configs carry `framing: LayoutFraming { revision, minX, minY, maxX, maxY, padding }` (revision 0 = absent; schema twins updated). Render passes `config.framing.scene()` into `Canvas2dScene.framing`; the host fits its measured viewport once per new revision and then dispatches `setCamera`.
- `zoomToPage` and `zoomToSelection` take no size arguments: they write `framing` with a per-dispatch `revision` (`zoom::framing_revision`) and the exact bounds (page rect, or union of selected frames) into the addressed window only. `setCamera` leaves `framing` untouched.
- `focusPreflightIssue` (editor command module, mounted by the panels crate too) writes `active_page_id` plus a framing request of the issue bounds to every Blueprint window. All three paths (`zoomToPage`, `zoomToSelection`, `focusPreflightIssue`) share `zoom::framing_revision`: a u32 FNV fold of the admitted operation's `authoring_seed` and `operation_id` plus the action name or issue id, so it is unique per dispatch and identical on replay. Without an operation it folds (previous revision, discriminator). Never 0 and never equal to the previous revision.
- `addPage`/`canvasDrop` page-write block in the play-app `handle` removed as well.

## Tests
- `blueprint/config/tests/fixtures/window/json` extended (chrome fields, preview kind, expectedConfigs, absorb); Rust and TS tests updated.
- `windows/zoom/tests/unit/{json,rs,oracle.ts}`: framing requests (bounds, revision), host viewport fit semantics for sample viewports, refusals, routing rows; oracle recomputes both with gl-matrix. Focus fixture `fit-camera.json` and `focus-fit-camera-oracle.py` now hold framing requests plus host-fit cameras. Mounted in the commands companion.
- `page_measure_is_scoped_to_the_addressed_canvas_window` now expects the toggle group for Blueprint.

## Rotation-Aware Framing and Window Page Lookup

- `zoom::frame_extent(&LayoutBounds) -> [x, y, w, h]` is the one axis-aligned extent of a frame turned by `rotation` about its centre (the pivot the IDML/STEP exporters use). `zoom::selection_bounds` unions these extents and `focusPreflightIssue::issue_target` returns the same extent (or `zoom::page_bounds` for a page), so `zoomToSelection` and preflight focus frame rotated frames completely. Both build their request with `LayoutFraming::request`; the duplicate `framing_request` is gone.
- Oracle `focus-fit-camera-oracle.py` derives the extent independently from the four rotated corners; fixture `🔣️fit-camera.json` gained four rotated cases (90°, 45°, -30°, 180°).
- `canvas::window_active_page_id(&WindowConfigSnapshot)` resolves the active page of an exact Blueprint or Preview window (each with its own config owner) and `canvas::page_or_first` the page fallback; clipboard (`window_page_id`, `window_page`) and the export tool job (`configured_page_id`) use them instead of per-site matches on the window kind.
- `LayoutPackageAssets` is exported by the export engine in every build: the production export-tool-job coordinator implements it.

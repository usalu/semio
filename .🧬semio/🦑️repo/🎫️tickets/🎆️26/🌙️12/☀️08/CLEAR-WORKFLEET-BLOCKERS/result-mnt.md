# Result MNT (12/12): draw mounted scene crate

## Findings
- 0aa75758822 (g1-server, 12/11) put a 464-line `mounted/🦀️.rs` declaring nine `#[path]` modules (`candidate-raster`, `candidate-assets`, `candidate-json`, `scene-bindings`, `scene-json-source`, `scene-json-turn`, `artboard-work`, `owned-lane`, `framing-work`). None exists in git (all refs), the worktree or `.cache`; not gitignored. Also missing: viewer canvas `📤️json/🦀️.rs` (`pub mod image_json`). Several names lacked VS16.
- The feature is a bounded-work, retained-memory pipeline that renders image (raster) layers into a Canvas2d raster-source page lane (`with_visual` 5-arg closure with `LaneView` + `MountedEditorArtboard`, `prepare_viewer`, `with_viewer_lane`, `render_mounted_pages`). The nine modules are tightly coupled state machines (ready/advance/take/close_step/close_demand/terminal_is_empty, exact byte budgets and wire format). Not recoverable from usage; no authoring ticket found (grep of tickets hits only unrelated docs).
- Outside dependents WERE affected: editor canvas, editor play-app, viewer, viewer canvas, mounted tests.

## Done (option c, extended to dependents)
Restored the HEAD~2 (4061a9d158a) state of the feature surface, removing the half-landed feature coherently:
- mounted `🦀️.rs` and `🧪️tests/🔬️unit/🦀️.rs` from 4061a9d158a (cp from git show).
- editor `🖥️play-app/🦀️.rs`: `with_visual` closures back to 3 args, `canvas_window::render(..., view_state.locale)`. Peer AddLayer/picker edits left untouched.
- editor `🪟️windows/🖼️canvas/🦀️.rs`: HEAD~2 `render` signature; scene built via `Canvas2dScene::base` (framework struct gained `raster_sources_json`/`overlay_layers_json`).
- viewer `🦀️.rs`: `prepare`, plain `with_visual` 3-arg; viewer canvas: dropped `image_json` mod + `render_mounted_pages`, uses `Canvas2dScene::base`.
- Left: orphan fixtures `👁️viewer/🧪️tests/🧫️fixtures/🖼️image/{📐️,🔣️}.json` and `🖼️asset` under mounted (unreferenced / separate).

## Abandoned feature
Raster-image layers in the mounted draw scene via page lane. Re-implementation needs its owner (g1-server author) to replicate the nine module dirs; if they reappear, restore from 0aa75758822 `mounted/🦀️.rs` and the dependents' diffs (`git diff 4061a9d158a 0aa75758822 -- <draw>`).

## Verified-by
- `repo cargo --store=shared --configuration=prototype -- check -p semio-s-artifact-draw-drawing-scene-mounted --tests`: Finished, exit 0 (43 min, cold; only test-code warnings).
- Editor follow-up (coordinator request): `DRAWING_ADD_LAYER_TOOL_IDS`, `DrawingAddLayerCommandJobFactory`, `draw_reserved_image` exist nowhere (repo, git all refs, store); they were only referenced from play-app by 0aa75758822, so the references (picker job override, factory registration, tool-id branch) were removed; play-app is byte-identical to 4061a9d158a. The clipboard `metadata` move into the interaction crate never landed (no `clipboard::metadata` there), so `clipboard/job/🦀️.rs`, `📋️metadata/🦀️.rs` and its unit test were restored from 4061a9d158a.
- `check -p semio-s-artifact-draw-drawing-editor --tests`: Finished, exit 0 (45 min, warnings only). Viewer crate not separately checked.

# Scene pages (house-memory-1222, changes 3 and 4)

## Design

- `SceneDoc::into_lanes(self)` moves the lane payloads out of a scene; `split_lanes(&self)` is now `self.clone().into_lanes()`.
  `carrier_text` takes the payload by value. `prepare_scene_pages` and `scene_surface_with_resources` take the scene by value.
  Payload bytes and page keys are unchanged.
- `ScenePageSlots<K, T>` and `scene_pages_once` (plugin window module): at most one `(key, Arc<PreparedScenePages>)` per window.
  A slot whose key no longer holds is removed before the successor is built. The build runs outside the owner lock. No key means
  build every time and keep nothing.
- Editor: `GestureOwner` holds the world and section slots (`world_pages`, `section_pages`, `scene_census`), cleared in `close_step`.
- Viewer: it had the empty instance owner; it now builds a `SceneOwner` (viewer world window) with the same lifecycle.
- No key when the render snapshot is not committed, or when the inference carries `InferenceFault` (`faulted`): a last complete
  inference shown under a new revision must not be kept under it.

## Key inputs

The window id keys the slot. The locale only names the surface and is applied when a page is published.

| Window | `SceneKey` |
| --- | --- |
| editor world | committed revision, whole `BimWorldWindowConfig`, selection, hover, gesture `Preview`, framing revision |
| editor section | committed revision, whole `BimSectionWindowConfig`, selection, utility, framing revision, `empty_section` label, overlay records |
| viewer world | committed revision, whole `BimViewerWorldWindowConfig`, marks (selection, hover) |

## Files

- `🧰️framework/🔨️modules/🖱️ui/🎬️scene`: the scene docs, `📜️doc`, three tests
- plugin `🪟️window` (and its `🚚️scene-resources` test with `🗃️scene-slots.json`), `🦀️.rs` exports, `🪟️window-kits/📝️text`
- stdio pdf page window and test, wfc bitmap output windows, fem `⚙️engine/🖥️app-surface` and its fem 3d callers
- BIM: model-graph instance (`faulted`), editor world and section windows, gestures, play-app, viewer and viewer world window,
  options panel test, editor unit test with `🗃️scene-keys.json`, viewer world window test with `🗃️scene-keys.json`
- Section window: only the block from the `render_over` docstring to the end of `//#region 🔖️Render` changed

## Unverified

- Nothing was compiled or run.
- Peak memory: the editor now retains one prepared scene per world and per section window between requests. Not measured.
- Slots of closed windows stay until the instance closes.
- Pre-existing, not changed: several fem 3d callers pass three arguments to the four-argument `world_3d_surface`.
- The note's change 2 (number format) is not done.

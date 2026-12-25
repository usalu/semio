# 🗺️ GIS map editor audit (read-only)

Scope: commands, gestures, selection, panels, toolbar and keyboard of the GIS map editor.
Method: source reading and `rg` only. No source file was modified; no cargo, build, test or git-modifying command was run. Nothing below was executed, so "works" means wired end-to-end in source, not tested.

Abbreviations (repo root = `/Users/ueli/Documents/semio`):
- `ED` = `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor`
- `TH` = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🧭️TiledMapHost`
- `HUB` = `🌎️hub/🧩️compositions/🌍️gis/🗃️apps/🗺️gismap/✏️editor`
- `SURF` = `🧰️framework/🔨️modules/🗺️surface/🗺️tiled-map`

## 🚦 Ranked gap list

### C1 · Critical · Feature commands have no UI trigger
- **Missing:** `addFeature`, `moveFeature`, `renameFeature`, `deleteFeature`, `patchPositions`, `setActiveExample`, `proposeBoundsRegion` are declared and implemented as commands but no canvas gesture, panel control, or context-menu entry dispatches them. Their only trigger is the generic palette/argument form.
- **Evidence:**
  - Manifest registers them as `app_command` / `command_args` (`ED/🧾️manifest/🦀️.rs:103-106`, `139-157`). None has `action_audience(..., Chrome)` (`198-205`), so `derive_audience` (`🧰️framework/🔨️modules/🛂️manifest/🕹️actions/🎯️audience-and-execution/🦀️.rs:46-52`) makes them `Agent`-audience.
  - `TH` dispatches only `interactionSelect`, `clearSelection`, `interactionHover`, `setCamera` (`TH/👆️map-pointer/🟦️.ts:42-50`, `126`, `196`, `242-245`, `260-283`). `rg` finds no `addFeature` / `moveFeature` / `renameFeature` / `deleteFeature` call site in any `.ts`/`.tsx` under `TH`, `HUB`, or the framework renderer.
  - Panel row action is visibility only (`ED/📌️panels/🗿️artifact/🦀️.rs:74`).
- **Fix:** Add a direct-manipulation layer that dispatches the existing verbs: add-at-click (palette-style "new position here"), move-by-drag on a selected feature, rename in an inspector field, delete from a selection. Keep the verbs as the single mutation path.

### C2 · Critical · No vertex editing or drag-to-move for routes and regions
- **Missing:** No drag gesture on features and no vertex-level edit of routes or regions. The host only pans on drag (`TH/👆️map-pointer/🟦️.ts:68-87`).
- **Evidence:**
  - `moveFeature` translates the whole feature (`ED/🎮️commands/🗺️features/🦀️.rs:236-271`, helper `111-133`).
  - No add-vertex, remove-vertex, or move-vertex command exists in the enum (`ED/🕹️commands-and-retained-jobs/🦀️.rs:10-29`).
  - New routes and regions get a fixed two-vertex segment or a fixed quad (`features.rs:138-144`), not a user-placed shape.
- **Fix:** Add `moveVertex`, `insertVertex`, `removeVertex` commands keyed by `(collection, featureId, index)` with the same typed-mutation pattern. Wire vertex handles in `TH` for the selected feature.

### C3 · Critical · No delete path from the UI
- **Missing:** No Delete / Backspace key, no delete entry in the context menu, no bulk delete.
- **Evidence:**
  - Keyboard handler handles only arrow pan and `+` / `-` zoom (`TH/🎞️map-render-effects/🟦️.ts:316-340`).
  - Declared keybindings are only `mod+z` and `mod+shift+z` (`ED/🧾️manifest/🦀️.rs:180-181`).
  - Feature context menu offers select, focus, and open-source (positions only) (`ED/🧭️play-app-editor/🦀️.rs:37-43`). Empty-canvas menu offers select-all, fit, clear-selection (`:45`). No delete item.
  - `deleteFeature` takes one `feature_id` (`features.rs:313-325`).
- **Fix:** Bind Delete and Backspace in `onMapKeyDown` to `deleteFeature` over the current selection. Add a feature menu item for delete and rename. Make delete take a list of ids so it can run over a multi-selection.

### H1 · High · Blank feature id silently acts on the newest feature (data-loss footgun)
- **Evidence:** `addressed_feature` returns `features.last()` when `feature_id` is empty (`features.rs:86-92`). The `featureId` argument defaults to `""` (`ED/🧾️manifest/🦀️.rs:61-63`) and `deleteFeature` takes `[collection, featureId]` (`:157`). `deleteFeature` is flagged destructive (`:107`), but a palette invocation with the default value deletes the last-added feature. The doc comment states this as intended (`manifest 59-60`).
- **Fix:** Make `featureId` required for `moveFeature`, `renameFeature`, and `deleteFeature`. Keep "newest" only as an explicit, labeled option, or drop it. Confirm destructive deletes in the UI.

### H2 · High · No property or rename editing UI
- **Missing:** The inspector is read-only and has no actions. Rename, set-property, and remove-property exist only as commands.
- **Evidence:**
  - `ED/📌️panels/🔍️inspection/🦀️.rs:43-78` builds only text rows. No row actions.
  - `set-*-property` / `remove-*-property` are defined (`features.rs:43-64`) and reached only through `property_edit_operations` / patch paths, never from a control.
- **Fix:** Make inspector rows editable (label, plus each payload key) and dispatch `renameFeature` / `set-*-property` on commit.

### H3 · High · Multi-select has no bulk operation
- **Evidence:** Multiple selection and marquee/lasso exist (`ED/🧾️manifest/🦀️.rs:89-94`; `TH/👆️map-pointer/🟦️.ts:206-245`). But every feature verb takes one id. The feature context menu acts only on `hits.iter().find(...)`, i.e. the first hit (`play-app-editor 34`), and the empty-canvas menu has no selection-based action except clear.
- **Fix:** Accept a list of ids for move, rename-prefix, and delete. Build the menu from the current selection, not the first hit.

### H4 · High (unverified) · Reachable `panic!` in retained-stamp transfer
- **Evidence:** `ED/📬️one-item-preparation/🦀️.rs:52-55` calls `ControlledRetirement::new(stamp).unwrap_or_else(|…| panic!(...))`. `ControlledRetirement::new` returns `Err` when `T::controlled_retirement_supported()` is false (`🧰️framework/🔨️modules/🌱️value/♻️retirement/🎮️controlled/🦀️.rs:144-147`). I did not confirm that `GisMapOneItemStampV1` (`:25-28`, only `#[derive(Clone)]` in this file) returns true. Its `RetireOwned` impl was not found in the GIS sources.
- **Fix:** Confirm the impl, or replace the `panic!` with a propagated `ValueError`. Add a test that transfers a stamp.

### M1 · Medium · Failed commands are silent no-ops
- **Evidence:** Unknown collection, unknown feature, empty label, or unparseable JSON all return `Ok(Emit::default())` with no fault (`features.rs:222-225`, `251-254`, `290-298`, `322-324`; `patch_positions` `358-361`). The rail shows success with nothing changed.
- **Fix:** Return a typed `Fault` (or a user-visible notice) for unknown id, empty label, and bad JSON.

### M2 · Medium · Undo/redo keybindings declared, GIS-side handling not traced
- **Evidence:** `mod+z` → `undo`, `mod+shift+z` → `redo` (`ED/🧾️manifest/🦀️.rs:180-181`). `TH` has no `mod+z` handling (`map-render-effects:316-340`). The GIS code does not implement undo; it relies on framework history verbs. I did not trace the shell keybinding dispatch, so whether undo covers GIS feature mutations is unverified.
- **Fix:** Trace the shell keybinding → history path with a test that adds a feature, undoes, and checks the document.

### M3 · Medium · Inspector shows no label or coordinates for routes and regions
- **Evidence:** `selected_feature` returns `None` for payload on routes and regions (`ED/📌️panels/🔍️inspection/🦀️.rs:84-89`). Only `kind` is shown for them (`:63-64`, `71-76`).
- **Fix:** Read `label` and geometry summary for all three collections.

### M4 · Medium (unverified) · No GIS-specific toolbar
- **Evidence:** The manifest declares no toolbar or ribbon. Layout is `edit::layout()` (`ED/🎭️modes/✏️edit/🦀️.rs:16`). Ribbon/toolbar comes from the shared framework. I did not read that framework ribbon, so I cannot say which GIS verbs appear in it.
- **Fix:** Define GIS toolbar groups (add, select, move, delete, layers, view) explicitly in the manifest.

### M5 · Medium · `openSource` ignores routes and regions
- **Evidence:** `ED/🎮️commands/🌐️shell/🦀️.rs:26` looks up only `GIS_MAP_OVERLAY_POSITIONS`. The context menu offers it only for positions (`play-app-editor 40-42`), so the UI is consistent, but a direct command call on a route id silently does nothing.
- **Fix:** Resolve the link for all collections, or reject non-position ids with a fault.

### L1 · Low · `expect` on constant envelope in config printer
- **Evidence:** `ED/🎭️modes/✏️edit/🪟️windows/🗺️map/🎚️config/🦀️.rs:65` (`print_dsl`). The input is a constant id, so it is effectively infallible.
- **Fix:** Propagate or move the id into a checked constant.

### L2 · Low · `setActiveExample` replaces the whole map with no visible confirm in GIS code
- **Evidence:** `ED/🧾️manifest/🦀️.rs:98-99`, `136-138`. Destructive flag is set. Whether the host confirms was not traced.
- **Fix:** Confirm in the UI, or offer undo as a single step.

## ✅ Verified working (wired end-to-end in source, not executed)

- **Feature mutation bodies**: add, move, rename, delete, patch-positions, patch-routes, patch-route produce typed mutations (`features.rs:205-402`). Action-name → typed-command mapping covers all 18 verbs (`play-app-editor:231-289`). The enum (`commands-and-retained-jobs:10-29`) and manifest tool list match.
- **Toggle layer visibility**: declared (`manifest:108`), row action on the document panel (`artifact:74`) and catalogue (`catalogue:44`).
- **Open source (positions)**: `openSource` → `Effect::OpenExternalUrl` (`shell:23-30`); context-menu item present (`play-app-editor:40-42`).
- **Propose bounds region**: emits `RequestServiceOperation` and never writes the map (`inference:25-27`).
- **Feature context menu**: select, focus-feature, open-source (`play-app-editor:37-43`). Empty-canvas menu: select all, fit, clear selection (`:45`).
- **Map gestures**: pan, wheel zoom, pick, rectangle and lasso marquee, hover, pinch (`TH/👆️map-pointer/🟦️.ts`, `TH/🎞️map-render-effects/🟦️.ts`).
- **Empty and error states**: `emptySceneLabel`, `rendererFailure`, `retryRenderer` (`TH/🟦️.tsx:25`; `map-render-effects` returns retry at `:340`).
- **Hub editor**: `HUB/🦀️.rs` is a 15-line wrapper with no logic gap.

## 🔎 Stubs and panics checked

- `rg` for `todo!`, `unimplemented!`, `TODO`, `FIXME`, `XXX` across `ED`, `HUB`, `TH`, `SURF`: no hits in production code.
- `SURF` production code: only two `expect` calls, in `🧱️vector-tiles/📦️mvt-decoder/🦀️.rs:186,190`, on `read_exact`-sized slices. Infallible.
- The remaining `unwrap` / `expect` / `panic` count in `SURF` (143 total) is almost entirely in `tests/` modules. I did not triage every test file.

## ⚠️ Not verified

- Whether the shell keybinding dispatcher routes `mod+z` to a GIS-aware undo (M2).
- Whether `GisMapOneItemStampV1` supports controlled retirement (H4).
- Whether the framework ribbon exposes any GIS verbs (M4).
- Runtime behaviour of any claim above. Tests were not run, per the read-only instruction.

# First-wave Rust review, 2026-12-23 (raster-colour)

Method: four read-only reviews by command folder and for the wgpu host. No builds. The fixes below are **not compiled and not tested**.
The findings come from tracing code; nothing was reproduced in the running app.

Paths: `A` = `✏️s/🔌️plugins/🖨️raster/…/🪆️subsets/✳️any`, `E` = `A/✏️editor`.

## Fixed (18 files, `review-first-wave-apply.py`, applied)

| Defect a user would notice | Fix |
|---|---|
| Deleting a layer never freed its image; after one 1500×1500 delete the next import was refused | `delete-layer` also removes the images only that subtree showed (covers the Delete key) |
| "Add layer" made a 512×512 layer on any canvas | New pixel layers take the canvas size (`add-layer`, `drop-layer-kind`) |
| Dragging a group on the canvas moved a locked layer inside it | `nudge-layer`, `transform-layer` ask for the structural permission |
| Gradient "Dithering" always answered "not valid" | `set-paint-tool` accepts the select's `on`/`off` |
| Tolerance and radius sent as text were refused | `action-bridge` turns them into whole numbers |
| Select all on a hidden layer said "source changed" | `raster.paint.layer-hidden` |
| Copying a photo ended in "internal error" | Both size refusals use `raster.clipboard.selection-too-large` |
| Fill or filter after crop or rotate failed with "internal error" every time | A transform drops the selection of that layer; a remaining mismatch is `raster.selection.extent-changed` (new EN/DE notice) |
| After Apply filter the filter showed twice | Applying ends the staged draft |
| `applyFilter`, `transformImage` now publish config | Lane table and its law test updated |
| Enlarging a layer counted the old image as kept | `admit_resize` releases it |
| A clone, heal, smudge, dodge or burn drag over ~123 samples was lost, then painting and panning stopped | The native gesture simplifies the path to 120 samples; an edit that cannot be encoded is dropped |
| The wgpu host kept every replaced image and re-decoded all assets on each change | It releases removed keys and uploads changed rows only |

Behaviour to check in the browser: the selection is gone after rotate, flip, crop and resize of the selected layer (undo does not bring it back);
a long retouch stroke follows its path in the native host.

## Open, larger (not fixed)

1. **Image budget**: 12,582,912 bytes hold one full 1500×1500 image (`E/🎞️reserved-import/🪜️base64/📏️image-storage/🦀️.rs:10`). Second import, duplicate, full mask and full shape are refused. Needs tiled or blob storage.
2. **Clipboard ceiling** 1,258,291 PNG bytes: photos at 1500×1500 cannot be copied, cut or pasted. Needs a binary or paged carrier.
3. **Image-tiles crate** `E/🫙️image-tiles/🦀️.rs:68` matches `RasterCommand::StoreImageTiles`/`LoadImageTiles`, which do not exist, and is a workspace member: expect a compile error until wired (tiles patches in this ticket).
4. **Unwired work**: select-opaque-pixels (asks select-pixels for method `opaque`, which it refuses), magic-erase, stroke, layer-style; stroke, style, tiles and merge-clipping identifiers have no notice and fail the fault-notice TS test.
5. **Moving several selected layers** is refused and the preview stays moved (`🗺️surface/🎨️paint/🕹️transform-tool/🦀️.rs:461`, `E/🎮️commands/📐️geometry/🧵️work/🦀️.rs:114`).
6. **Merge down/merge layers ignore clipping** (`🧰️scene-helpers/🦀️.rs:28`, `🧲️merge-layers/🖱️selection/🦀️.rs:59`).
7. **Catalogue panel rows do nothing** (`E/📌️panels/🛍️catalogue/🦀️.rs:40`): no action on the rows.
8. **Stale selection** can still clip paint and Delete after `resizeImage`, a layer resize or undo (`🚫️paint-refusal` `selection()` compares no extent).
9. **Mask removal and cut** still leave their images behind.
10. **Selection spans never decode** from record, text or binary config (`A/🧬️schema/🎯️selection/📦️coverage/🔁️codec/🦀️.rs`); a session with a selection may fail to reload.
11. **Escape** does not cancel brush, move, guide or crop drags in wgpu (`🗺️surface/🎨️paint/⌨️keyboard/🦀️.rs:162`); a cancelled stroke may leave its preview.
12. **Silent no-ops**: move tool on a locked layer, paint tools with no layer, marquee on a hidden layer; wgpu scene sync swallows document and upload errors.
13. **React long retouch strokes** beyond ~2,000 samples exceed the retained item limit (plausible).
14. **Retouch streaming**: simplification is lossy for very long native strokes; streaming like the brush would not be.
15. Smaller: empty selection stored as an empty `Some`; `dropLayerKind` makes a pixel layer from any unknown kind; text edit refused at 64 images; default layer names are English only.

## Tests

| Behaviour | Test (Rust not compiled; TS run) | Third party | Undo |
|---|---|---|---|
| Deleting a layer frees its images | `delete-layer/🧪️tests` (mounted in the commands-2 companion) | lodash, passes | inverses restore the document |
| Long retouch path fits one action | `🗺️surface/🎨️paint` `retouch_paths_fit_one_action`, fixture `🪢️stroke-fit` | three.js distance check, passes | one edit, covered by the retouch mutation rows |
| Filter shown once; transform drops the selection | `published` rows in `pixel-edit/🧪️tests/fixtures.json` | none | **selection and draft are session config: document undo does not restore them** |
| Dithering | `set-paint-tool/🧪️tests` | Ajv, passes | session setting, restored by setting it again |

Two dev-dependencies are new (`serde_json` in commands-paint, `semio-ui-scene` in raster-io): the lockfile needs a refresh.

## Selection and undo

Settled: opt-in framework rule, see `notes-config-follows-undo-2026-12-23.md`.

## Seen, not ours

`raster.composite-work-transferred` is classified in the fault-notice fixture but no longer in any raster source: the second failure of that test.

Not reviewed: React host beyond tool arguments, compositor internals, staged-memory release inside jobs, codec internals.

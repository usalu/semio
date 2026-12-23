# Geometry commands: transform, nudge, image size, canvas size, crop

Base: `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor` (`E`).

## Changed

- New crate `semio-s-artifact-raster-raster-editor-geometry` (`E/🎮️commands/📐️geometry`): payloads and pure pipelines of
  `transformLayer`, `transformSelection`, `nudgeLayer`, `resizeImage`, `changeCanvasSize`, `cropCanvas`.
- New crate `semio-s-artifact-raster-raster-editor-geometry-work` (`…/📐️geometry/🧵️work`): one retained work for all six.
- Registered: `app_commands!` rows, commands `Cargo.toml`, raster workspace `Cargo.toml` (two members, `semio-framework-pixels-resample`),
  `📋️build-owners.json`, `RasterGeometryJobFactory` in `🧵️retained-commands`, rows in the wire and action bridge laws.
- Fixtures regenerate with `geometry-fixtures.py` in this ticket (selection transform, layer placement).

## Follow-up

- `transformSelection` and a selected-pixels nudge move the selection (`SetPixelSelection` in the same emit, Config lane).
- `resizeImage` scales guides (`change-guides` in the same edit).
- `RasterGeometryJobFactory` is generic and lives in the work crate; the editor root keeps a type alias. Root sources at last check:
  218,440 bytes by a source walk (not the repo's admission check), after concurrent changes by others.
- Rust tests in `📐️geometry/🧪️tests`: whole-document resize, moved selection, undo of each command's mutations.

## Open: undo does not restore the selection

Undo dispatches only against the document store; the selection lives in the config store. After undoing a transform the
pixels return and the selection stays at the new place. If the image grew, the selection extent no longer matches and the
selection is refused as empty. Fix: the framework undoes the config edits of a command together with its document edit.

## Tested

`bun test` on the five new TS files: 19 pass, 0 fail.

## Not verified

No Rust was compiled or run.

## Not done

- Mutations `transform-selection` and `resize-document` do not exist. Both commands emit existing mutations in one edit:
  `add-layer-asset`, `change-layer-pixels`, `change-layer-mask`, `change-layer-transform`, `remove-layer-asset`,
  `change-guides`, `change-canvas`. Reason: the host's retained pixel path applies one layer and target per mutation; new
  leaves need host publication work.
- `transform-image` still has its `bilinear` flag instead of a filter. No materialize intent was added.
- The job preview is a stage label only (the preview is `&'static [u8]`).
- No Rust test drives the retained work or the factory.
- `app-assembly` lines were not in place at last check.

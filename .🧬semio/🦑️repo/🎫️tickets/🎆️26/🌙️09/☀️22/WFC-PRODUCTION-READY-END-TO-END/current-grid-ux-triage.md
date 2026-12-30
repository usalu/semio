# Current grid UX triage

Read-only source and test inspection; no tests were run. Paths below are relative to `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/`.

## Largest confirmed gap

Grid2d tile media authoring supports only a solid-colour vector square or a one-pixel bitmap. `🔲️grid2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🔲️grid/🦀️.rs:177` offers only those kinds and colour; `✏️editor/🦀️.rs:775` always builds `solid_media`, replacing the tile media. Its description at line 1336 explicitly says it redraws the tile. The current action therefore does not offer authoring of detailed image/vector/child media. Verify other import routes and real-world interaction before treating the whole product as unable to import any media. A useful next step is a typed media import/edit workflow that preserves authored content, with undo and cross-format fixtures.

## Other remaining gap

The 2D rule editing command changes direction and allowed only: `🧬️schema/🧬️mutations/🔀️change-rule/🦀️.rs:1` and `:13` explicitly leave the tile pair fixed, and the command arguments at the grid window line 186 have no tile selectors. Correcting a rule endpoint requires deleting and recreating it.

## Historical findings now stale

- 2D example switching is declared destructive and described as one undoable step (`✏️editor/🦀️.rs:1327`, `:1353`); no runtime confirmation was verified.
- Both grids now expose label and rule edits (2D grid window lines 71–72; grid3d editor line 1208). This does not imply all rule fields are editable.
- 2D resize rejects extents above 128 (`🧬️schema/🧬️mutations/📐️resize-grid/🔺️diff/🦀️.rs:11`, snapshot `:16`); 3D rejects more than 262,144 cells (`🧱️grid3d/.../🧬️schema/🧬️mutations/📐️resize-grid/🔺️diff/🦀️.rs:11`).
- 2D media command now uses typed colour/kind, not raw JSON (grid window lines 177–184).
- 3D colour change refuses mesh-child replacement; unit test at `🧱️grid3d/.../✏️editor/🧪️tests/🔬️unit/🦀️.rs:456` asserts that behaviour. Tests were inspected, not executed.

## File import follow-up

Grid2d already has a generic picker, but it imports a whole grid, not tile media: `✏️editor/🎮️commands/📤️media/🦀️.rs:46` emits `Effect::RequestFileOpen` with `read_as: text`, `import_action: importMediaFile`, and a 384 KiB cap; lines 59–63 parse the selected file and emit `replace_content`. The editor registers it as an artifact route (`✏️editor/🦀️.rs:422–424`). The tile-media command arguments inspected above have only tile ID, kind and colour; they have no file argument. No separate tile-image route appeared in the Grid2d editor search.

The existing bitmap app demonstrates first-class image import: `🖼️bitmap/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs:153–156` declares a picker request and a hidden import command with `ActionArgDef::file_drop(&IMPORT_EXTENSIONS, media::BITMAP_FILE_RAW_BYTES)`. The clean integration is a separate tile-targeted picker and import action using the existing `RequestFileOpen` effect and file-drop contract, carrying the target tile ID through the request, decoding via the existing image exchange infrastructure, then emitting the existing undoable tile-media mutation. Confirm shell argument propagation and supported decoders before implementation; this is a design direction, not a verified drop-in.

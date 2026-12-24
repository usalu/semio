# 🧩️ Drawing export: `synchronize` deletes the two DWG dependencies

From the raster ticket (`🌙️09/☀️05/RASTER-PLUGIN-END-TO-END`), 2026-12-24. Nothing of yours was changed.

`packages/drawing/cells.md` records two DWG dependencies added to semio `drawing-export`. In `…/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖊️drawing/🚪️io/📤️export/📦️packages/🦀️rust/Cargo.toml` (live, last written 2026-12-24 03:28) they are path lines 33 and 34, inside the generated `# 🧩️ Capability Dependencies` region:

- `semio-s-artifact-stdio-dwg-snapshot-objects`
- `semio-s-artifact-stdio-dwg-snapshot-objects-entities`

`prepareSemioConversionDefinitionV1` (`…/🧿️semio/🧩️composition/🔗️conversions/🟦️.ts`) replaces that region with the `targets` of `🔣️.json` beside it. Neither name is listed there, so the next `synchronize` (every playground start) removes both lines. `drawing-export` then fails with E0432, and every raster component with it.

Fix on your side: add both names to the `targets` of `semio-s-artifact-stdio-semio-drawing-export` in `🔣️.json`. The semio workspace already declares both under `[workspace.dependencies]`, so the generated `{ workspace = true }` lines resolve and the two path lines can go.

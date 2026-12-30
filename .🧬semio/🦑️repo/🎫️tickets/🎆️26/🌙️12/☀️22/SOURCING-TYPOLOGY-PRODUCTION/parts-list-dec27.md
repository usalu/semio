# 🧾️ Parts list / Stückliste (agent `parts-list`, 27 December)

All product edits are in `/Users/ueli/t/s26`. Nothing Rust was compiled or run.

## Done

- Command `exportCuratedParts` (`export-curated-parts`, appended as the last enum row), button "Parts list" / "Stückliste" between CSV and 3D model, manifest, publication contract, transfer work, component descriptor `🔣️.json`.
- Download `parts-list.html` / `stueckliste.html` in the window's language: title, date (UTC), one row per curated object in table order with picture (same `picture_paths` drawing as the pool, from coarse solids or the inline mesh), name, module and typology, count, dimensions, mass per piece and total, condition, source and further stored facts; totals per material and overall; GWP. A4 print CSS, repeated table header, unsplit rows, escaped text, CSP `default-src 'none'`, no script, no external reference.
- Built in steps like the CSV export (fine solids for measures, then coarse solids for the picture), refused above the 4 MiB export bound.
- Per material volume and mass under the editor's Curated table, only with more than one material, at most 12 lines plus the rest summed. The geometry cache now keeps the volume per material next to its totals.

## Decisions

- Unknown is stated; an overall sum with a missing piece reads "not known" followed by the sum of the known values and the number of pieces without one.
- Condition, source and facts come only from values the object stores, never from a definition default.
- Materials are totalled by their label without the closing bracketed remark ("Spruce (adjacent)" counts as "Spruce"). `material_name` in `🧾️domain/🧱️materials/🦀️.rs`.
- GWP: summed only where the declared unit converts: kg CO2e, per kg (times mass), per m³ (times volume). Values per m² (`⬜️concrete-slabs` `gwpA1A3`, `🏡️wood-walls` `gwp`) are printed in the row but counted as lacking, because no definition states which area they refer to.
- The viewer's Curated window has neither the button (it exports nothing today) nor the material lines.

## Observed, not changed

- Some definitions give cut-outs a material (`void`, "Open void" in concrete slabs at 1 kg/m³, "Opening" in concrete walls at 2500 kg/m³). The engine counts them in volume and mass, so the CSV, the Curated total and these material totals all include them. Worth checking in the definitions.

## Checked

- `uv run 🧪️tests/🧾️parts-list/🐍️.py` (in the subset folder): "parts list: ok" (totals, dates, escaping recomputed from the fixture).
- `rustfmt --emit stdout` parses the 14 touched or new Rust files; component `🔣️.json` parses.

## Unverified

- Compilation and every Rust test (new: `🧱️materials` unit, `🧾️parts-list` unit, transfer unit, `🧺️curated-rows` unit, `🌉️actions`).
- The `html.parser` check of real documents: run the transfer crate tests with `SEMIO_GLB_OUT=<dir>`, then `uv run 🐍️.py <dir>`.
- Look of the printed page and of the lines under the table in a browser.
- `Cargo.lock` entries (five files) were edited by hand.
- `🛂️.descriptor.semio` is build output and was not regenerated.

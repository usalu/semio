# 🎨️ Item 26: IFC material colours and quantities (2026-12-23)

Status: **uncompiled**, call sites not applied (rows: `registry-rows-1223.md`, "Item 26"). Without them export and import behave as before.

`A` = `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any`.

## Built

| Crate | Folder | What |
| --- | --- | --- |
| `semio-s-artifact-bim-model-ifc-styles` | `A/🚪️io/📤️export/🏗️ifc/🎨️styles` | `apply`: per material `IfcColourRgb` → `IfcSurfaceStyleShading` → `IfcSurfaceStyle` (2x3 via `IfcPresentationStyleAssignment`) → `IfcStyledItem` → `IfcStyledRepresentation` → `IfcMaterialDefinitionRepresentation`, plus an `IfcStyledItem` per body item of every product with a material (own or of its type; layered: outermost layer). `read`: colour per `IfcMaterial` from that representation, else from styled bodies of other tools' files. |
| `semio-s-artifact-bim-model-ifc-quantity-check` | `A/🚪️io/📥️import/🏗️ifc/📐️quantities` | `Check`: compares the file's length, area and volume quantities with the computed `ElementQuantity` of the imported element (tolerance 1e-3); messages in `en` and `de`. |

## Findings

- The import did not read `IfcColourRgb` at all: it takes colour from the `Semio_Authoring` rows (`Red`, `Green`, `Blue`), and the streaming reader drops the style records (`UNREAD`). Own files already round-trip; rows 5 and 6 add foreign-file colours. Semio rows stay the first source.
- A model stores no derived quantity. The only quantities the import turns into fields are storey `GrossHeight` and railing `Height` (unchanged). The rest is verification only.
- The importer's notes are English strings, so the row asks for `en`; `de` is there for when notes are localised.

## Tests

Fixtures `🧫️fixtures/🔣️.json` and Rust tests `🧪️tests/🔬️unit/🦀️.rs` in both crates (Rust not run). Oracle: standard library only, `python3 -I <crate>/🧪️tests/🔮️oracle/🐍️.py`; both ran and passed. ifcopenshell is not installed.

## To check after applying the rows

- Exported bytes change: golden `.ifc` fixtures and any byte or entity-count comparison of the export must be regenerated.
- Existing round-trip tests assert empty import notes. A quantity note there is either a real difference between export and re-import or a wrong mapping in `computed`; neither could be checked without a build.
- `🌊️stream/🧫️fixtures` uses `IFCCOLOURRGB` as its "record no mapping reads"; it is now kept. Its assertions compare chunked with whole import, so they should still hold.

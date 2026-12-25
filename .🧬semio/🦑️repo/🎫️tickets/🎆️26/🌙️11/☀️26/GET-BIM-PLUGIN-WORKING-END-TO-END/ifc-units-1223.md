# IFC import: file units (2026-12-23)

The BIM IFC import never read the unit assignment: a millimetre file came in 1000x too large. Nothing is applied; no cargo ran.

## Patches
| Patch | Applies to |
|---|---|
| `ifc-units-1223.patch` | live, after `import-offset-notice-1223.patch` (`git apply --check` passes) |
| `ifc-units-spatial-for-features.patch` | live, after both: `🏛️spatial` only (bim-features' area) |
| `ifc-units-1223e.patch` | `~/.frz/bim-1223e` (`git apply --check` on a scratch copy, `patch -p1 --dry-run` on the tree) |

Without the spatial patch the georeference law of the notice patch fails: its millimetre case now reports metres (`2600000 1200000 500 m` instead of `... mm`).

## What it does
- One place: `📥️import/🏗️ifc/📏️units` (`to_si`), run by `map` before anything is read. It rewrites points, point lists, extrusion depths, profile sizes, layer thicknesses and offsets, elevations, stair and door/window sizes, typed measures in property sets and quantities into m, m², m³ and rad, and makes the unit assignment say so. Directions, ratios, counts and compound plane angles stay. A file already in SI is not copied. It paces every 64 instances, so progress and cancel work as before.
- Resolver: `LengthUnitWork` (stdio) is extended, no second one: `UnitKind` (length, area, volume, plane angle), `of_kind` and `of_unit` (a unit a property, quantity or CRS names itself). SI prefixes (squared and cubed for area and volume) and `IfcConversionBasedUnit` (foot, inch, degree) were already there for length. Rust and TS, with 6 new shared vectors.
- Missing or invalid unit: read as SI, with a note in EN and DE (`ifc-length-unit-assumed`, `-area-`, `-volume-`, `-angle-`, `ifc-value-unit-assumed`). Area, volume and angle only when the file has such a value.
- `IFCDIRECTION` records moved out of `Geometry::points` into `Geometry::directions`; they shared one map with points and would have been scaled.
- `footing.ifc` got a metre unit assignment (it had none, so its report count would have changed).
- Export is unchanged (metres).

## Map conversion
- IFC4: eastings, northings and height are in the `MapUnit` of `IfcProjectedCRS`, else in the project unit; all are restated in metres and `MapUnit` becomes metre.
- `Scale`: only the georeference; building geometry is never scaled by it. Physical factor = `Scale × map unit / project unit`.
  - Missing: physical 1.0 (left unset, which means 1.0 once both units are metres). **Deviates from the schema's literal default** (1.0 on the raw numbers), which would blow a millimetre building up 1000 times on a metre map. Stated in the docstring.
  - Stated (both units in metres): within 1 % of 1.0 it is a surveying factor and kept (0.0009996 on mm with a metre map gives 0.9996).
  - Within 1 % of `map unit / project unit`: the units were left out, so the factor is divided by that ratio and the rest kept (literal 0.9996 gives 0.9996, literal 1.0 gives 1.0), note `ifc-map-scale-unit` (EN/DE: file value, factor it would have meant, value used).
  - Any other factor: kept unchanged, note `ifc-map-scale-unusual` (EN/DE).
  - No readable `MapUnit` and `Scale` within 1 % of the project unit in metres (0.001 mm, 0.3048 ft): the map unit is metre, note `ifc-map-unit-from-scale` (EN/DE).
- IFC 2x3: `ePSet_MapConversion` is restated the same way, with `MapUnit` (a unit name) of `ePSet_ProjectedCRS`; `Scale` follows the rules above, and no row is added when it is missing. The sets may hang on the project or a site.
- No readable map unit, none told by the scale, and a project unit other than metre: note `ifc-map-unit-assumed` (EN/DE) names the project unit.
- Wording checked: the [buildingSMART georeferencing guide v2.0](https://www.buildingsmart.org/wp-content/uploads/2020/02/User-Guide-for-Geo-referencing-in-IFC-v2.0.pdf) types the three values as `IfcLengthMeasure`, puts the 2x3 sets on `IfcProject` and **does not mention `MapUnit` or a fallback**; the IFC4 ADD2 TC1 `IfcProjectedCRS` page does not state one either. The fallback is our rule.
- Site placement offsets are ordinary points, so they are in metres too.

## Round trip through our export (for bim-features, which writes it)
- Export is in metres: project length unit metre, `MapUnit` the metre unit on `IfcProjectedCRS` (IFC4) and `'METRE'` in `ePSet_ProjectedCRS` (2x3), `Scale` always written as the model's factor.
- Import of that file: eastings, northings, height, rotation and scale equal the model's (1e-9), and no `ifc-map-*` note. Project and map unit are equal, so nothing is ever read as left out.
- Fixtures "our export: …" pin this for IFC4 (`MapUnit` `$`) and 2x3 (no `MapUnit`), the minimum an export may write. A law exporting a real model and importing it again belongs with the export.

## Review (Sonnet, 2026-12-23)
Fixed: (1) the `Cargo.toml` path to `stdio-ifc-geometry` had one `../` too many; (2) 2x3 `ePSet_MapConversion` ignored `MapUnit`; (3) an invalid IFC4 `MapUnit` stayed in the converted document; (4) no note named the unit of a map system without its own.

## Tests and verification
- Fixture `📏️units/🧫️fixtures`: the same house in m, mm, ft (with degrees), m with degrees, no assignment and invalid length unit; tolerance 1e-6. Rust law runs both the one-piece and the stream reader; a second law covers the IFC4 and IFC 2x3 property-set map conversion cases (13 and 7: scale missing, 0.001, 1.0, surveying factors, millimetre, foot, our export), each scale case also checking that a point is only converted by the length unit.
- Ran: the independent Python oracle (`🔮️oracle/🐍️.py`, own Part-21 reader; IfcOpenShell is not installed): ok. The TS resolver over the 40 old and 6 new vectors with a minimal graph adapter under node: 0 failed (the repo's TS test file itself was not run). `rustfmt` parses the Rust.
- Expected values come from `📏️units/🧪️tests/🔮️oracle/🐍️.py` (independent of the importer), rerun on both variants: ok.
- `rustc` (no cargo) on `to_si` with the real unit resolver and graph trait and stubbed Part-21/notes: compiles, its future is `Send`, the 8 map cases pass, and every number of the mm, ft and degree houses equals the metre house after conversion.
- Not run: cargo, so the crates, both Rust laws and the importer itself are not compiled; the TS test file; the IfcOpenShell oracle of the notice patch.

## For bim-features
`map_sets_of` in `~/.frz/features1223-r1` reads the `ePSet_*` sets from the site only; the guide and IfcOpenShell put them on `IfcProject`, so foreign 2x3 georeferences are missed (and its export writes them on the site).

## Merge with bim-features (`~/.frz/features1223-r1`)
Files both change: model `Cargo.lock`, `📤️export/🗒️notes/{🦀️.rs,🧫️fixtures}` (only five rows appended), `📥️import/🏗️ifc/{🦀️.rs,🌊️stream/🦀️.rs,📦️packages/🦀️rust/Cargo.toml}`. In a dry run on that tree, 2 of 3 hunks of `📥️import/🏗️ifc/🦀️.rs` fail. There `Import::notes` holds `Note`, so `to_si` should return `Vec<Note>` (drop the `bilingual` map). Other hunk lines: `map` takes `Cow<Part21Document>`; the stream passes `Cow::Owned`.

## 1223e differences
The energy `Cargo.lock` there has no `ifc-2` package, so it is not touched.

## DXF underlay and gbXML (report only)
- DXF underlay (1223e): `$INSUNITS` is read and used as the scale; an unstated unit starts at 1 with a "calibrate" notice. No 1000x fault. Small gap: codes 17 to 24 (including US survey units) count as unstated.
- gbXML import (energy): `lengthUnit`, `areaUnit` and `volumeUnit` are read and applied to coordinates and quantities; an unknown unit refuses the file. No fault. BIM has no gbXML import.
- Not wired: `📐️quantities::Check` compares raw file quantities with metres. It has no production caller today; one must pass it the converted document.

## Scale change (2026-12-23, later)
Both unit patches regenerated. `git apply --check` passes in order on scratch copies (notice, units, spatial for live; `patch --dry-run` on `~/.frz/bim-1223e`). The Python oracle passes on both variants, `rustfmt` parses `📏️units/🦀️.rs`. No cargo and no `rustc`, so the earlier stubbed compile does not cover this change. The spatial patch is unchanged.

## Scale rule, second change (2026-12-23)
Both unit patches regenerated (the two rules above; the earlier "stored 1.0" behaviour is gone). New cases: IFC4 and 2x3 for 0.001 and 0.3048 without `MapUnit` and a factor of 5; 0.9996 literal (IFC4 case changed, 2x3 added). `git apply --check` passes in order on scratch copies, `patch --dry-run` on `~/.frz/bim-1223e`, the Python oracle passes on both, `rustfmt` parses `📏️units/🦀️.rs`. No cargo and no `rustc`.

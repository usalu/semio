# Import: report the dropped georeference (2026-12-23)

Patch `import-offset-notice-1223.patch`. `git apply --check` passes on live. Not applied. No cargo, so Rust is unbuilt and untested; the Python oracle was not run (`ifcopenshell` is not installed).

## What the patch does
- `📥️import/🏗️ifc/🏛️spatial`: `georeference` adds an import note for
  - a site placement with x, y, rotation, or a z other than `RefElevation`, when the file has buildings on that site (without a building the world coordinates stay in the geometry);
  - every `IfcMapConversion`: CRS name, eastings, northings, height, rotation, scale.
- Numbers are printed in the file's own unit (`mm`, `m`, `ft`, …; `MapUnit` for the map conversion).
- Each note is English and German (`bilingual`), with codes `site-placement-dropped` and `map-conversion-dropped` in the `🗒️notes` table and catalogue. The diagnostic code stays `bim.ifc.import.skipped`.
- Test: fixture `🏛️spatial/🧫️fixtures/🌍️georeference/🔣️.json` (IFC 2x3 in mm, IFC4 map conversion, both, and a no-note case), a law in the spatial unit tests, and the IfcOpenShell oracle `🧪️tests/🔮️oracle/🐍️.py`.
- The notes hunks also apply after `converge-1223e-2-io.patch` (checked on a scratch copy).

## DXF underlay (1223e `2-underlays`, not live)
- `offset_of` (underlay kit paths): a drawing farther from its file origin than 10 times its size is stored relative to its lower-left corner; `offset` and `bounds` are kept in the file row, so the coordinates are not lost.
- `position` (`📥️import/🖇️underlay/📋️plan`): the file origin goes to model 0,0 only for a DXF with a known unit that lands within `ORIGIN_REACH` = 1000 m of the window centre. Otherwise the drawing is **centred on the window**.
- The import notice (lines, unit, skipped) does **not** say that it was moved or by how much. That is silent loss of the placement; it needs its own notice with the offset. Not changed here.

## Found on the way, not fixed
- The IFC importer never reads the length unit (no `IFCSIUNIT` / `IFCCONVERSIONBASEDUNIT` in `📥️import` or the reader): a millimetre file imports 1000 times too large. More serious than the offset.
- `IfcGeometricRepresentationContext.WorldCoordinateSystem` is ignored, and an offset there is neither applied nor reported.
- IFC 2x3 georeference in `ePSet_MapConversion` property sets is not reported.
- Not checked: whether the editor shows import diagnostics to the user.

# 🗣️ Texts in English and German (2026-12-23), private copy only

`S` = `~/.frz/features1223/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any`. **Nothing was compiled and no Rust test ran.** Checked: the Python notice check passes, `rustfmt` parses the changed Rust files, measured crates are under the limits (house 113,870 bytes, authored 142,999, gestures 198,221, export-model 95,897, viewer 109,551, io 52,280). The terminology crate was not measured (about 800 bytes added).

## Built
- **Fault notices:** editor `bim.import.unreadable`, `bim.view.parent-missing`, `bim.create.invalid` (new keynote code). Viewer registers `fault_notices` for its six `bim.model.viewer.*` codes, with labels in the viewer terminology.
- **Fixture:** `S/✏️editor/🧪️tests/📣️fault-notices/🔣️.json`, read by one Rust test in the editor and one in the viewer. `🐍️.py` beside it also fails on a `fault`/`refusal`/`Err`/`ok_or` literal in editor or viewer that the fixture lacks.
- **Import notes:** IFC and BCF importers return coded `Note`s; the English and German rows are in `📤️export/🗒️notes`. `importModel` notice: title line with the line count, then the lines in the reader's language. Diagnostics carry both languages. The report issue of a natural IFC file lists both.
- **Field values** (`field_codecs::localized` / `canonical`): top, profile, baluster, infill, stringer, wall joins and issue viewpoint show German words in a German panel; `setField` accepts either language.
- **Names in outputs:** schedule name, type and host cells in the CSV report, XLSX and the retained CSV job; the synchronous export path and BCF read the named model.
- Tests updated for the new note type.

## Deviations and open
- Tags, dimension-free drawing texts and sheet tables still print the number. They come from language-neutral inferences; a number reads the same in both languages, and words there need a language-keyed inference.
- The gbXML IO serializer (paged source) has no reader language and keeps reading the stored model. The command export of gbXML is named. The reference jobs (`CsvJob`, `ExportJob`) are unchanged. IFC property sets built from schedules were not checked.
- Still English only, outside the listed items: the DXF, DWG and XLSX "lossy" notes, the `bim.hub.*` diagnostics, the presence action names (`Type Line` and so on; the framework descriptor holds one string) and the wall `location` value.
- Other field syntaxes (selectors, scopes, anchors, schedule columns, sorts, filters) were not reviewed for English words.
- With no view (headless `importModel`) the notice lists both languages. `setField` without a view still assumes English for quantities, as before.

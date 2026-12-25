# 🏷️ Generated names, second pass (2026-12-23), private copy only

`S` = `…/✳️any/🧬️schema`. **Nothing was compiled; no Rust or TypeScript test ran.** Checked: the changed Rust files parse (`rustfmt`), three edited JSON schemas load, the naming fixture's Python reference passes. Measured crates are under the limits (dispatch-context 222,708 bytes / 3,762 lines, inference core 205,937, snapshot 195,377, editor 166,135, viewer 110,251, export-model 98,449); hubs and model-diff were not measured.

## Built
- **No naming pass per render:** `ModelInferenceSession::shown_model` keeps the named model per committed revision and language (`Arc`, none when every row is named). `instance::shown_model` serves render body, plan body, viewer and the mounted IFC/BCF/gbXML exports. A view without a committed revision (running tool preview without a render operation) still forms it per call. Window chrome no longer names the model: it names only the rows it lists (`naming::label`).
- **Project language:** new `Project.language` (`""`, `en`, `de`) in Rust, patch, `set-project-info`, JSON, TS, GraphQL, proto, SQLite (column `bim_project.language`), properties panel with English and German choices.
- **Its effect:** `naming::mark` (tags, sheet tables, schedule rows, CSV report, XLSX) prints the shown name in the project language, else the number as before; `project` is in the graph's `READS` and in the schedule, annotation and sheet dependencies. gbXML and energy IO serializers use `in_project_language`. Editor exports use project language, else the exporter's, and the notice says which.
- **Export paths:** mounted gbXML and its note scan read the named model; `ExportJob::new` and `CsvJob::new` take a locale (tests updated); `CsvJob` names name/type/host cells like the synchronous path. XLSX sheet names use the shown mark.
- **Texts:** DXF/DWG/XLSX lossy notes and all `bim.hub.*` diagnostics carry English and German (two lines); the wall location field shows and accepts German words.
- **Tests added:** `printed` cases in the naming fixture (Rust and Python), session test for the per-revision, per-language cache.

## Open
- **Presence action names** ("Type Line", …) stay English: `MutationLeafDescriptor::display_name` in the framework is one string and `Mutation` has no localized label. Needs a framework change.
- With no project language the gbXML and energy serializers write the stored model, so unnamed elements have no name there.
- The sheet export command still names the model once per written page.
- The cache is formed anew after each change (one pass over all rows); it is not patched per diff. Not measured on a large model.
- TypeScript SQLite counts, oracles and examples were not run against the new column.

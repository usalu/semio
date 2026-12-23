# 🏙️ Work package `building` — cells

State from code reading on 2026-12-23. "leaf" = code exists; tests not yet re-run.

| Artifact | Format | Dir | State | Evidence / gap |
|---|---|---|---|---|
| bim model | ifc 2x3 | I | written, not built | deserializer leaf `📥️import/🧩️deserializers/…/🏗️ifc/🔖️2x3`; natural codec (`.ifc` open/drop) declared and wired in play-app, not exercised in a shell |
| bim model | ifc 4 | I/E | written, not built | leaves `…/🏗️ifc/🔖️4`; natural codec saves IFC4; `exportModel ifc4`; `importModel` |
| bim model | ifc 2x3 | E | written, not built | leaf `📤️export/🧵️serializers/…/🏗️ifc/🔖️2x3`; `exportModel ifc2x3` |
| bim model | ifc 4x3 | E | written, not built | `Schema::Ifc4x3` (IFC4X3_ADD2), `exportModel ifc4x3`, importer accepts it; no registered Serializer entry of its own; no ifcopenshell oracle |
| bim model | bcf | I/E | written, not built | leaves `…/💬️bcf/🔖️2.1`; `importIssues`, `exportModel bcf` with notice |
| bim model | glb | E | written, not built | leaf `…/🧊️gltf/🔖️2.0`; `exportModel glb` with notice; gltf-crate oracle test |
| bim model | dxf, dwg | E | written, not built | leaves `…/🖋️dxf/🔖️r12`, `…/📐️dwg/🔖️ac1024` (plan linework, layer per storey and kind); dxf and acadrust oracle tests |
| bim model | pdf | E | written, not built | leaf `…/📖️pdf/🔖️1.7`, `export-sheets` |
| bim model | csv | E | written, not built | leaf `…/📊️csv/🔖️rfc4180`; `export-schedule-csv`, `exportModel csv`; csv-crate oracle test |
| bim model | xlsx | E | written, not built | leaf `…/📕️xlsx/🔖️ecma-376`; `exportModel xlsx`; calamine oracle test |
| bim model | json | I/E | written, not built | full-snapshot leaves `…/🧾️json/🔖️rfc8259`; `exportModel json`, `importModel`; round-trip + serde_json test |
| bim model | svg, gbxml (xml) | E | written, not built | leaves `…/🎨️svg/🔖️1.1`, `…/📰️xml/🔖️1.0`; `exportModel svg`/`gbxml` (gbxml warns in the button label only); quick-xml oracle tests |
| energy model | idf | I/E | written, not compiled | natural codec, `export-model idf`, `import-model` |
| energy model | epjson, json, txt, zip | I/E | written, not compiled | `export-model <format>`, `import-model` (whole-document load); tests in `✏️editor/🔀️file-transfer` |
| energy model | epw | I | written, not compiled | leaf `📥️import/…/🌦️epw` checks the file and binds the weather link; `select-weather-file` uses it |
| energy model | ifc | I | written, not compiled | crate `…-energy-model-import-ifc` (bim importer + energy export); not offered in the editor |
| energy model | csv, xlsx results | E | written, not compiled | library leaf: all tables; `export-results`: surface rows of the current run only |
| energy model | epw, ifc | E | n/a | recorded with reasons in the io-mesh fixture |

# 🏷️ Generated names (2026-12-23), private copy only

`S` = `…/✳️any/🧬️schema`. **Nothing was compiled; no Rust or TypeScript test ran.** Checked: the changed Rust files parse (`rustfmt`), the two edited JSON schemas load, the Python reference of the naming fixture passes. Snapshot crate after the change: `{"files":18,"bytes":194092,"lines":2872,"embedded":{"files":3,"bytes":5347}}` (limits 262144 bytes, 32 files, 4000 lines). Other crates were not measured.

## Built
- Schema: snapshot map `numbers` (element id → `ElementNumber {kind, number}`) in Rust, JSON, TS, GraphQL, proto, SQLite (table `bim_element_number`, Rust and TS mapping, census) and in the three `.dsl.semio` examples (empty). No diff mirror: only the applier writes it.
- Assignment: `ModelDiff::apply` → `naming::number_rows` for the touched rows that are unnamed. Number = 1 + max(highest number ever given to the kind, count of authored names of the kind). A number stays when its element is deleted, so undo restores it.
- One function: `S/📸️snapshot/🏷️naming` (`shown_name`, `named`, `mark`, `column_name`, `Language` en/de). Plan: "Plan <storey>"; detail: "Detail <view>"; elevation: side from its plane; storey at level 0: "Ground floor"; component: family name and number; openings count per door, window, void.
- Creators now store no name: gestures, grid columns, component placement, `createEntity` (numbered kinds), `createView`, starter. View, sheet, schedule, annotation style, family, terrain and foundation type accept an empty name (whitespace only is still refused); two blank-name fixtures now use `" "`.
- Consumers: editor bodies and chrome and the viewer render a `named` model; picks, entity label, keyboard announcement, schedule window cells, schedule CSV (synchronous path), mounted IFC/glb/json/etc. export, sheet export. Export notice says which language (the exporter's; the design has no project language).
- Test: `🏷️naming/🧪️tests` (fixture, Rust, Python): both creation orders, "Door 3"/"Tür 3", authored name wins.
- Updated the expectations of the starter, chain, point, sweep, route, place, create-entity, create-view and editor default-name tests.

## Deviations and open
- **Language-neutral inference prints the number only**: tags ("3" for an unnamed door), dimension-free drawing texts, and schedule name/type/host cells outside the two patched consumers (retained CSV job `🧵️.rs`, XLSX, report CSV, sheet tables, IFC psets built from schedules).
- **Mounted gbXML** (paged source) still reads the stored model, so unnamed elements have no name there. Energy, BCF, the reference `ExportJob` and the DXF/DWG paths were not switched either except where they go through `encode`.
- `named` runs on every body render (one pass over all rows, one write per unnamed row); it is not cached per revision. Measure on a large model.
- A deleted element's number row remains, so create followed by its inverse leaves one row in `numbers`; inverse laws on unnamed creations must allow it.
- The `name` property field shows the shown name; committing it unchanged authors it.
- Text notes and leaders still store a generated default text ("Text note 1"); it is content, not a name. Coordination issue titles and IFC import fallbacks are unchanged.
- Views sharing a shown name (two "South") are no longer suffixed.
- `Cargo.lock` not updated; `export-model` crate gained a dependency on the quantities crate.
- `family_counts` in the place gesture is now used by its test only.

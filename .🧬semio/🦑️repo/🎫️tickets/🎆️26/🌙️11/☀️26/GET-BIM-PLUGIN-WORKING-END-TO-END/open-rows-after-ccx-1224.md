# 🗺️ Rows of `feature-matrix-1223.md` still open once `~/.frz/ccx` is built (2026-12-24)

Plan for the version after next. Sorted by what a daily user of a BIM program misses first.

**Basis.** The `built-1223-*.md` reports, `wired-1224.md`, `reachability-1224.md`, and name searches in `~/.frz/ccx` for rows no report covers. Nothing was compiled or run, so "built" below means written, not working. The order and the effort are judgement, not measurement.

**Paths** were checked in `ccx`; which of them a change will need is a reading-only judgement. **Effort** is one agent's writing time, without compile queue or tests run: **S** under 30 min, **M** 30 to 90 min, **L** 2 to 4 h, **XL** more than 4 h.

## Lanes (who can work side by side)

| Lane (one agent) | Entries | Owns | Collides with |
| --- | --- | --- | --- |
| **0 Split**, alone and first | none | Over or near the crate limit per the build notes: `E` (279,674 of 262,144 B), `E/🧩️entities` (255,907), `I/🗺️plan-linework` (3,978 of 4,000 lines). Cargo manifests. | everything |
| **A Schema** | 2, 3, 8b, 11, 22, 23, 24 | `SCH`, `I/🕸️model-graph`, `E/🧩️entities` | B and D (below). Do not split A: its entries edit the same registries |
| **B Canvas and tools** | 1, 5, 6, 7, 8a | `E/🧵️gestures`, `E/🎛️chrome` | A: `TOOL` (22, 23, 24), `E/🧵️gestures/✂️reshape` (2). C: `E/🎭️modes/✏️edit/🪟️windows/🧊️world` (6). A: CSV (3, 6) |
| **C 3D and views** | 4, 9, 18, 25 | `R/🧊️world`, `E/🎭️modes/✏️edit/🪟️windows/🧊️world` | A: `I/🖼️view-linework`, `I/🗺️plan-linework` (2, 11, 18). Order inside the lane: 9, 4, 18, 25 |
| **D Sheets and output** | 12, 15, 21, 27 | `IO/📤️export` (not `🏗️ifc`), `I/📄️sheet-layout`, `I/🪧️annotation-layout` | A: `I/📄️sheet-layout/📋️tables` (3 and 21), `IO/📤️export/📊️csv` (3, 27) |
| **E Project and import** | 13, 14, 16, 17, 20, 28, 29 | `IO/📥️import`, `E/📌️panels`, `🖼️assets` | A: `IO/📤️export/🏗️ifc` (20 only in `🎨️styles`), `SCH` (17) |
| **F Shell and framework** | 10, 19, 26 | `🧰️framework` (outside the subset) | none in BIM, except `E/📋️manifest` (26) |

**Shared by all lanes: `CMD`, `TOOL`, the label files `L` and Cargo.** Add rows with small targeted edits and never rewrite such a file. One agent at a time edits `M/🦀️.rs` (A; 17 asks A), and `Cargo.toml` members (announce it, then run the lock stage once).

## Paths

Short paths start at the subset root. `E` = `✏️editor`, `S` = `🧬️schema`, `I` = `S/💡️inferences`, `M` = `S/🧬️mutations`, `IO` = `🚪️io`, `R` = `🖌️render`, `＋` = new (name is a proposal). Windows = `E/🎭️modes/✏️edit/🪟️windows`.

- `SCH` (any stored field): `S/📸️snapshot` (entity or values folder, plus `🔣️.json`, `🟦️.ts`, `🛰️.proto`, `🔗️.graphql`), `S/🔺️diff` (`🦀️.rs`, `🩹️patches`), `M/🦀️.rs` and `M/<mutation>`, `IO/🪶️sqlite/📸️snapshot`.
- `CMD` (any command): `E/🦀️.rs`, `E/📋️manifest`, `E/🔀️args-bridge`, `E/🧪️tests/⌨️completeness`, `E/🎮️commands/📦️packages`.
- `TOOL` (any new tool, includes `CMD`): `E/🪛️utilities`, `E/🎮️commands/🛠️arm-utility`, `E/🧵️gestures/🦀️.rs`.
- `L`: `E/🗣️terminology/{🎮️command-and-argument-labels, ⚠️fault-and-utility-labels, 🏠️model-and-window-labels, 🔍️review-and-schedule-labels}`; notices in `E/📢️fault-notices`.
- Cargo (every new crate): `../../../../Cargo.toml`, `../../../../Cargo.lock`, the crate's `📦️packages/🦀️rust`, `📋️build-owners.json` at the repo root.

## 1 Daily work

| # | Matrix row | What is still missing | Effort | Lane | Touches |
| --- | --- | --- | --- | --- | --- |
| 1 | 12 Temporary dimensions | Editable distances on the selection. Only live readouts while drawing exist. | L | B | `E/🧵️gestures/{🎯️select (+🤏️grips), 🫧️overlay, ⌨️typed, ＋⏱️temporary-dimensions}`, `E/🎮️commands/{⌨️engagement-input, 📨️engagement-submit}`, Windows `🗺️plan`, `L`, Cargo |
| 2 | 17 Wall profile edit | Sketched outline of a wall (gables, steps, cut-outs that are not openings). Needs schema. | L | A | `SCH` (`🧱️entities/🏗️construction`, `M/＋set-wall-profile`), `I/{🧱️wall-layout, 🧊️element-solids/🧱️walls, 🪟️opening-frames, 🖼️view-linework/🏛️vertical, 🧮️quantities}`, `IO/{📤️export,📥️import}/🏗️ifc/{🏰️walls,🧱️walls}`, `E/🧵️gestures/{✂️reshape, ＋🧱️profile}`, Windows `📐️section`, `TOOL`, `L` |
| 3 | 22 Calculated schedule columns | The crate exists, no user path reaches it: schema field, about 20 exhaustive matches, editor, CSV, sheets. Plan: `schema-design-rows-1223-schedules.md`. | L | A | `SCH` (`📸️snapshot/{🔍️properties-values, 📋️schedule-kit, 🔩️schedule-kit-values}`), `I/{📋️schedules (+🗂️rows, 🧮️table), 🧾️calculated-columns, 🖌️graphics, 📄️sheet-layout/📋️tables}`, Windows `{🧮️schedule, 📄️sheet}`, `E/🎮️commands/{📋️edit-schedule, 📊️export-schedule-csv}`, `IO/📤️export/📊️csv`, `L` |
| 4 | 8 View graphics in 3D | 3D applies hiding only: no override colour or halftone. No pin mark in 3D or section. | M | C | `R/🧊️world`, Windows `{🧊️world, 📐️section}`, `I/{🖌️graphics, 🖼️view-linework/🔖️markers}` |
| 5 | 16, 19, 20 Terrain, scope box, revision cloud | Rotate, mirror and copy refuse clouds and terrain; no context menu or keys; clouds drawn without a view land on the first plan view. | M | B | `M/{🧙️modify (+🗺️map, 👯️copies), 🚚️move-elements, 🎡️rotate-elements, 🔀️mirror-elements, 👯️copy-elements}`, `E/🖥️play-app` (context menu), `E/📋️manifest` (keys), `E/🧵️gestures/🏔️site` |
| 6 | 24 Project units | Tool options, on-canvas readouts, camera and section box stay metres; CSV and XLSX stay SI. | M | B | `E/🧵️gestures/{🦀️.rs, 🎯️select, 🪟️opening, 🧭️session}` (hard-coded `{:.2} m`), `E/🎛️chrome (+🧰️tool-options)`, Windows `🧊️world`, `I/📏️units`, `IO/📤️export/{📊️csv, 🧵️serializers/🗿️artifacts/📕️xlsx}`, `L` |
| 7 | 5, 6 Detailing | Region holes, arcs, colour, line style; options bar for pattern, insulation width, break size. | M | B | `E/🎛️chrome (+🧰️tool-options)`, `E/🎮️commands/🧰️set-tool-option`, `E/🧵️gestures/📏️annotate/🖊️drafted`, `E/🧩️entities/🖊️drafting`, `I/🗺️plan-linework/🖊️drafting`, `L`; `colour` also `SCH`, so ask A |
| 8a | 11 Fillet | Fillet of curved members. | M | B | `E/🧵️gestures/🪃️fillet`, `E/📢️fault-notices`, `L` |
| 8b | 14 Stairs | U stair turning right (schema). | S | A | `SCH` (`📸️snapshot/💠️values` `StairFlight::UTurn`, `M/🧮️set-stair`), `M/🧙️modify/🗺️map`, `I/{🪜️stair-runs, 🧊️element-solids/🪜️stairs, 🗺️plan-linework/🪜️stairs}`, `IO/{📤️export,📥️import}/🏗️ifc/🪜️circulation`, `E/🧩️entities/{🔤️field-codecs, ➕️create-rows, 🧮️field-tables}`, `E/🧵️gestures/📍️point` |
| 9 | (large coordinates) | 3D and glTF send absolute 32-bit positions, so georeferenced models jitter. Not a matrix row; queued in `generated-names-1223.md`. | M | C | `R/{🧊️world, 🦴️structure}`, Windows `🧊️world`, `IO/📤️export/🧊️gltf (+🌳️scene)`; shared helper patch in the framework |
| 10 | 30 History panel, conflict notices | Framework work; not checked in BIM. | L | F | `🧰️framework`; in BIM nothing named a history panel |

## 2 Every project

| # | Matrix row | What is still missing | Effort | Lane | Touches |
| --- | --- | --- | --- | --- | --- |
| 11 | 21 Colour-fill legends, symbol legends, area plans | Area schemes exist; no coloured fill, legend or area plan drawing. | L | A | `SCH` (`📸️snapshot/{🖼️views, 🧷️views-values}`, `M/{📽️create-view, 🔭️set-view}`), `I/{＋🗺️legends, 🖼️view-linework, 🗺️plan-linework, 📄️sheet-layout}`, `IO/📤️export/📄️sheets`, `E/🎮️commands/🔭️create-view`, `L`, Cargo |
| 12 | 38 North arrow | None. The true north angle is already stored. | S | D | `I/📄️sheet-layout (+🧾️title-block)`, `IO/📤️export/📄️sheets/{✒️ink, 🎨️svg, 📖️pdf, 🖋️dxf}`, Windows `📄️sheet`, `L` |
| 13 | 29 New project from template | Missing. | M | E | `E/🎮️commands/＋🆕️new-from-template`, `🖼️assets`, `📚️examples`, `CMD`, `L` |
| 14 | 35 Load families or types from another file | Missing. | M | E | `E/🎮️commands/＋📚️load-types`, `E/📌️panels/{🛍️library, 🪑️families}`, `E/🧩️entities/🗐️type-copies`, `IO/📥️import/🦀️.rs`, `CMD`, `L` |
| 15 | 34 PNG and JPEG export of views | Missing. | M | D | `IO/📤️export/＋🖼️raster`, `E/🎮️commands/{📤️export-model, 📄️export-sheets}`, `E/🎛️chrome`, `CMD`, `L`, Cargo |
| 16 | 28 DXF model import | Missing (DXF underlays and sheet export are built). | L | E | `IO/📥️import/＋🖋️dxf` (reuse `🖇️underlay/〰️linework`), `IO/📥️import/🦀️.rs`, `E/🎮️commands/📥️import-model`, `L`, Cargo |
| 17 | 27 IFC merge under undo, linked models | Import replaces the document. | XL | E | `E/🎮️commands/📥️import-model` (`load_effect`), `IO/📥️import/{🏗️ifc, ＋🔀️merge}`, `M`; linked models also `SCH` |
| 18 | 23 Sun | Position and light only: no sun path, no drawn shadows, not in the viewer. Path and shadow geometry exist in `I/☀️sun`. | M | C | `I/☀️sun/{🛤️path, 🌑️shadows}`, `R/🧊️world`, Windows `🧊️world`, `I/🗺️plan-linework` (plan diagram), `👁️viewer/{🎭️modes/👁️view, 🎮️commands}` |
| 19 | 29 Help and onboarding | Missing. | L | F | `E/📌️panels/＋❓️help`, `E/📋️manifest`, `L`; tour mechanism is shell work |
| 20 | 25, 26 IFC | No `IfcFillAreaStyle` for hatches; terrain of other tools only reported. | M | E | `IO/📤️export/🏗️ifc/🎨️styles`, `IO/📥️import/🏗️ifc/{🏞️site, 🌊️stream}`, `I/🏁️hatch` |
| 21 | 38 Language leftovers | Presence action names are English (framework); tags and sheet tables show numbers without a project language. | M | D | `I/{🪧️annotation-layout (+🌀️curves), 📄️sheet-layout/📋️tables}`; presence: `E/👥️presence` and `🧰️framework` |

## 3 Now and then

| # | Matrix row | What is still missing | Effort | Lane | Touches |
| --- | --- | --- | --- | --- | --- |
| 22 | 31 Stacked walls | Missing. | L | A | `SCH` (`🧱️entities/🏗️construction`, `M/{🪵️create-wall-type, 🔨️set-wall-type}`), `I/{🧱️wall-layout, 🧊️element-solids/🧱️walls, 🗺️plan-linework/🧱️walls, 🖼️view-linework, 🧮️quantities}`, `IO/{📤️export,📥️import}/🏗️ifc/{🏰️walls,🧱️walls}`, `E/🧩️entities`, `L` |
| 23 | 33 MEP fittings | Elbow, tee, transition. | L | A | `SCH` (`M/{💧️create-mep-element, 💨️set-mep-element}`), `I/{🌀️mep, 🧊️element-solids/🌀️mep, 🗺️plan-linework/🌀️mep}`, `IO/📤️export/🏗️ifc/🌀️mep`, `IO/📥️import/🏗️ifc/🌀️mep`, `E/{🧩️entities/🌀️mep, 🧵️gestures/🌀️route}`, `TOOL`, `L` |
| 24 | 32 Model lines, masses | Missing. | L | A | `SCH` (`M/＋create-, set-, delete-` for both), `I/{🧊️element-solids, 🗺️plan-linework, 🖼️view-linework, 🕸️model-graph}`, `E/🧵️gestures`, `TOOL`, `L`, Cargo |
| 25 | 36 Visual styles, walkthrough camera | Partial and missing. | L | C | `R/🧊️world`, Windows `🧊️world (+🎚️config)`, `E/🎮️commands/{🎥️set-camera, 🪟️set-view}`, `CMD`, `L`; a style stored on the view is `SCH`, so ask A |
| 26 | 37 Custom shortcuts | Missing; shell work. | M | F | `🧰️framework` (shell); `E/📋️manifest` holds the defaults |
| 27 | 39 OBJ, STL, COBie export | Missing. | M | D | `IO/📤️export/{＋🔺️mesh, ＋📒️cobie, 🦀️.rs}`, `E/🎮️commands/📤️export-model`, `E/📋️manifest` (format choices), `E/🎛️chrome`, `L`, Cargo |
| 28 | 39 gbXML, glTF, CSV import | No user path. `IO/🔀️hubs/📥️import` already turns `mesh`, `model` and `brep` hub data into components, so check that route for glTF first. | L | E | `IO/📥️import/{＋🧊️gltf, ＋🌿️gbxml, ＋📊️csv}`, `IO/🔀️hubs/📥️import`, `E/🎮️commands/📥️import-model`, `L`, Cargo |
| 29 | 39 Point clouds | Missing. | XL | E | `SCH`, `IO/📥️import/＋☁️point-cloud`, `R/{🧊️world, 🗺️plan}`, `E/🎮️commands/📥️import-model`, `CMD`, `L`, Cargo |

## No longer open (written, unverified)

Rows 1, 2, 3, 4, 7, 9, 10, 13, 15, 18, and the main part of the rows listed above. Row 13 (mixed values) was "to verify": the properties panel shows `Mixed` and sets all selected, with a unit test that has not run.

Corrected against `ccx` while adding paths: the **keynote schedule** (was in entry 7) exists (`ScheduleCategory::Keynote`, rows and window label). Partly present: sun path and shadow geometry (18), mesh hub import (28). No "IFC sheet export" entry was in this list.

## Before building more

1. Compile and run the tests of what is written; `after-1223e-batch.md` has the commands. Several features have no tests (entity rows, the new drafting tools, their IFC mappings, see `built-1223-detailing-2.md`).
2. See each feature in the browser. Reachability was checked statically only; some commands take raw text from the palette (`reachability-1224.md`).
3. `sheets-dxf` needs one `BIM_BLESS=1` run and its Python oracle; the lock stage must run for the new dependencies.

# 🔎 BIM plugin audit against Revit / ArchiCAD / Vectorworks expectations (read-only)

**A** = `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any` (relative to repo root `/Users/ueli/Documents/semio`).
**Frozen** = `~/.frz/bim-1223e/` (same `A` path, read only, nothing written).

Method: read sources and manifest, grep English names and folder names in `A` (rs, ts, tsx, feature, json, graphql, proto, dsl.semio), diff the source file lists of live and frozen trees. Nothing built, nothing run.
Status: **WIRED** = exists and reachable from a manifest action, panel, window or command. **UNREACHABLE** = code exists but no UI entry point. **PARTIAL** = some of it exists, or it is data without UI. **MISSING** = no code or label found.

Counts: live editor non-test Rust lines 30,053; live source files 10,874; frozen 11,197. Frozen-only files 352, live-only 29.

## 1. Types, families, materials

| capability | status | evidence (path relative to A, and what is lacking) |
|---|---|---|
| Type editor (type parameters in one place) | PARTIAL | Type entities and `set-*-type` mutations exist (`🧬️schema/🧬️mutations/`). Field tables per type in `✏️editor/🧩️entities/🧮️field-tables/🦀️.rs`. No dedicated type editor window; types are edited through the properties and library panels. |
| Duplicate type | MISSING | No `duplicate` type action. Only element duplication (`✏️editor/🎮️commands/📋️clipboard-actions/🦀️.rs`, `duplicateSelection`). `create-*-type` only creates from scratch. |
| Type vs instance properties | WIRED | `PropertySource = Own \| Type \| Default` (`🧬️schema/💡️inferences/🟦️.ts:6`). Override panel `✏️editor/📌️panels/🔍️properties/🎚️overrides/`. |
| Parametric family editor | WIRED | Window `✏️editor/🎭️modes/✏️edit/🪟️windows/🧬️family/` with `fam-table` and `🖥️play-app` body key (`🖥️play-app/🦀️.rs:190`). Actions `editFamily`, `openFamily` (`📋️manifest/🦀️.rs`). Mutations `set-family-parameter`, `create-family-solid`, `family-rules`. |
| Library browser | WIRED | Panel `✏️editor/📌️panels/🛍️library/`, panel `🪑️families/`, action `searchFamilies`, command `🪑️browse-families`. |
| Load family from file | MISSING | No import-family path. `importModel` (`✏️editor/🎮️commands/📥️import-model/`) replaces the whole document from an IFC or model JSON file; no family or library file load. Grep `load.?family`, `import.?famil`: only parameter-set names hit. |
| Material appearance (colour) | UNREACHABLE | `Material.color: Rgb` is stored (`🧬️schema/📸️snapshot/🧱️entities/🏗️construction/🦀️.rs:30`). No colour field in `🧮️field-tables`; tests assert `colour` is `bim.set.field-unknown` (`✏️editor/🎮️commands/🩹️set-field/🧪️tests/`). |
| Hatch patterns | MISSING | Only `hatch` mode of the envelope view (`🖌️render/🌡️envelope/`) and fills becoming outlines in DXF/PDF export (`🚪️io/📐️drawing/🦀️.rs`). No hatch pattern entity or fill pattern setting. |
| Physical material data | WIRED | `density`, `conductivity`, `specific_heat`, `category` are editable fields (`✏️editor/🧩️entities/🧮️field-tables/🦀️.rs:260-263`). Thermal data on types: `set-type-thermal-data`. |

## 2. Worksets, layers, phases, design options

| capability | status | evidence (path relative to A, and what is lacking) |
|---|---|---|
| Worksets | WIRED | Options panel `✏️editor/📌️panels/🧭️options/🦀️.rs` (create workset, visibility); `set-workset`, `set-element-workset`; per-window visibility in `✏️editor/🎮️commands/🪟️set-view/🦀️.rs` (`WorksetVisibility`). |
| Layers (CAD layers, object styles, line weights) | MISSING | No layer entity or category visibility. "layer" hits are wall-type build-up layers and render planes. |
| Phases on elements | WIRED | `phase` field on walls, columns, beams, slabs, roofs, curtain walls (`🧮️field-tables`). Mutation `set-element-phase`. Enum `Existing, New, Demolished, Temporary` (`🧬️schema/🔗️.graphql:263`). |
| Phase filter on views | WIRED | `view_phase` in `set-view` (`✏️editor/🎮️commands/🪟️set-view/🦀️.rs:100-102`), inference `🧬️schema/💡️inferences/🎭️phase-visibility/`. Filter is one of the four fixed phases. |
| Custom phases, phase graphic overrides | MISSING | Phase set is a fixed enum; no phase definition editor, no per-phase line or fill overrides. |
| Design options | WIRED | Options panel and `OptionSelection` in `set-view`; mutations `create-design-option`, `set-design-option`, `set-element-option`. |

## 3. Site, sun, north, geolocation

| capability | status | evidence (path relative to A, and what is lacking) |
|---|---|---|
| Sun study / sun path / shadows | MISSING | Grep `sun`, `solar`, `shadow`, `daylight` in editor, render, io: only solar absorptance constants for EnergyPlus export (`🚪️io/📤️export/🔋️energy/🧱️library/🦀️.rs`). |
| Geolocation (lat, long, elevation) | PARTIAL | Fields `latitude`, `longitude`, `elevation` via `set-site` (`✏️editor/🧩️entities/🧮️field-tables/🦀️.rs:76-77`). No map or location picker. |
| True north | PARTIAL | Field `true_north` (`🧮️field-tables/🦀️.rs:79`, label `🏠️model-and-window-labels/🦀️.rs:175`). No north arrow drawn in plan or world render. |

## 4. Rendering, styles, camera

| capability | status | evidence (path relative to A, and what is lacking) |
|---|---|---|
| Visual styles (wireframe, hidden line, shaded) | PARTIAL | Hidden-line removal only in sheet and linework inference (`🧬️schema/💡️inferences/🖼️view-linework/👁️hidden-lines/`). World window draws solids (`🖌️render/🧊️world/`). No style switch in view config. |
| Photoreal rendering, shadows, materials in render | MISSING | No ray or path tracing; grep `ray.?trac`, `path.?trac`, `photoreal`, `shadow`: 0 hits. |
| Walkthrough / first-person camera | MISSING | `set-camera` only: orbit pose for world, 2D pose for plan, section, sheet (`✏️editor/🎮️commands/🎥️set-camera/🦀️.rs`). Grep `walk`, `fly`, `first.?person`: no camera path. |
| Orbit / plan / section / sheet views | WIRED | Windows in `✏️editor/🎭️modes/✏️edit/🪟️windows/` (plan, section, sheet, world, family, schedule); `createView`, `setView`. |

## 5. Collaboration

| capability | status | evidence (path relative to A, and what is lacking) |
|---|---|---|
| Presence | WIRED | `✏️editor/👥️presence/` (16 files), coordination panel `✏️editor/📌️panels/🤝️coordination/`. |
| Comments / issues | WIRED | `create-issue`, `create-issue-comment`, `raiseIssue` action; diagnostics panel `📌️panels/🚨️diagnostics/`. |
| History (undo / redo) | PARTIAL | `undo` and `redo` bound (`📋️manifest/🦀️.rs`, `COMMAND_KEYBINDINGS`). No history or change-log panel; grep `history.?panel`, `activity`: no UI. |
| Conflict handling | MISSING | Grep `conflict`: 0 hits in model code. Stale base revision is only refused (`🖥️play-app/🦀️.rs`, `canonical_base_revision`). No conflict list or resolution UI. |

## 6. Project, units, settings

| capability | status | evidence (path relative to A, and what is lacking) |
|---|---|---|
| Project info | PARTIAL | Field table `✏️editor/🧩️entities/🔎️project-and-lookup/🦀️.rs:20-24`: name, description, author, organization, phase names. No project number, address, client, issue date, status. |
| Units (length unit, display precision, imperial/metric) | MISSING | No unit setting. Numbers fixed in millionths of their unit (`🧩️entities/🔤️field-codecs/🦀️.rs:10`). Only a "unit label" for family parameters. |
| Application settings | PARTIAL | Config is per view or per window (`🎚️window-config/`, `🎚️config/`). No preferences UI. |

## 7. Input, help, onboarding

| capability | status | evidence (path relative to A, and what is lacking) |
|---|---|---|
| Keyboard shortcuts (defaults) | WIRED | `COMMAND_KEYBINDINGS` (23 rows), `GESTURE_KEYBINDINGS` (11 rows), utility hotkeys (`🪛️utilities/🦀️.rs:134`). Keyboard drawing (`🧵️gestures/⌨️typed/`). |
| Custom (user-remapped) shortcuts | MISSING | Table is compiled in (`📋️manifest/🦀️.rs:102-112`). No keymap file or remap UI; grep `rebind`, `keymap`, `customi[sz]e shortcut`: 0. |
| Command palette / search | WIRED | Actions carry `in_palette` and descriptions (`📋️manifest/🦀️.rs:166`); 342 command description references (`cmd_*_describe` labels). The host renders the palette; A supplies the metadata. |
| Tooltips | PARTIAL | Command descriptions exist, but no hover-tooltip layer on canvas or panel items found (grep `tooltip`: 1 doc comment). |
| Help (help window, docs link, shortcut sheet) | MISSING | No help action, window or label (0 "Help" label rows in `🗣️terminology/`). |
| Onboarding / tutorial | MISSING | Grep `tutorial`, `onboard`, `welcome`, `getting started`: 0 hits. |
| New project from template | MISSING | Examples exist (`📚️examples/`, `🖼️assets/` house, office, demo), but there is no "new from template" action. `applyTemplate` is for property templates. `🌱️starter` creates prerequisite entities, not projects. |

## 8. Accessibility

| capability | status | evidence (path relative to A, and what is lacking) |
|---|---|---|
| Accessible names and descriptions | WIRED | `accessible(node, name, description)` (`✏️editor/🧰️kit/🦀️.rs:80-84`), used for windows and panels (`🖥️play-app/🦀️.rs:240-262`). |
| Keyboard-only operation | PARTIAL | Keyboard drawing and keybindings exist, and a surface "drives without a pointer" (`🖥️play-app/🦀️.rs:240`). No keyboard-only test of the whole editing flow. |
| Focus management | PARTIAL | Focus only for typed dimension fields (`✏️editor/🧵️gestures/🦀️.rs:146-148`). No focus order or focus-visible spec found. |
| Screen reader announcements | PARTIAL | Names and descriptions exist; no live-region or announcement code found. |

## 9. German and English texts

| capability | status | evidence (path relative to A, and what is lacking) |
|---|---|---|
| Label coverage EN/DE | WIRED | 1,535 label rows in `✏️editor/🗣️terminology/*/🦀️.rs`, each with EN and DE. 0 empty DE values. |
| Identical EN and DE text | PARTIAL | 49 rows identical in both languages, for example `Text`, `Name`, `Phase`, `Material`, `Filter`, `Export`, `Id`, `X`, `IFC 2x3 (STEP)`. Cognates are acceptable, but review each. |
| Hard-coded English user text | PARTIAL | 47 `fault(...)` / `refuse(...)` lines in 25 non-test files use English literals, for example `✏️editor/🎮️commands/🪟️set-view/🦀️.rs:50` and `:167` ("Workset is missing"), although the label `fault_view_workset_missing` exists. Other literal UI names are bilingual pairs. |
| Localized fault and preview texts | WIRED | Inline JSON `{"en":…,"de":…}` for previews (`🎮️commands/📤️export-model/`, `🔎️analyse-model/`, `📄️export-sheets/`). |

## 10. Other capabilities checked

| capability | status | evidence |
|---|---|---|
| Export to PDF, IFC, DXF, BCF, glTF, CSV | WIRED | `🚪️io/📤️export/`, actions `exportModel`, `exportSheets`, `exportScheduleCsv`. |
| Import from IFC, BCF, JSON | WIRED | `importModel`, `importIssues`, `🚪️io/📥️import/`. |
| Clash detection | WIRED | Diagnostics `ClashWallWall` etc. (`🧬️schema/💡️inferences/⚠️diagnostics/`). |
| Underlays (DWG, DXF, PDF, image trace under model) | MISSING in live | Live has only the snap kind "Storey below" (`snap_underlay`). Frozen tree has a full feature, see section 11. |

## 11. Frozen tree (`~/.frz/bim-1223e`) versus live

**Features in frozen, not in live**

| capability | status in frozen | evidence (path relative to A in frozen tree) |
|---|---|---|
| Underlays: import DXF, PDF, PNG, JPEG as bounded steps | Present, looks wired | `🚪️io/📥️import/🖇️underlay/` (readers `〰️linework`, `📋️plan`, `🖼️picture`, tests and fixtures). |
| Underlay commands and panel | Present, looks wired | `✏️editor/🎮️commands/🖇️underlays/` (bridge, arguments, notices, packages, pictures, windows); `✏️editor/📌️panels/🤝️coordination/📦️packages/🦀️rust/🪞️mirror/` references `underlay`; manifest uses `underlay_commands::arguments::of` (`📋️manifest/🦀️.rs:88`). |
| Underlay mutations | Present | `🧬️schema/🧬️mutations/`: `create-underlay`, `create-underlay-file`, `create-underlay-chunk`, `set-underlay`, `delete-underlay`, `delete-underlay-chunk`, `delete-underlay-file`; `🧬️schema/🖇️underlay-kit/`. |
| Underlay snapping, view cascade | Present | Snap `underlay` in `toggleSnap`; `delete-view` cascades underlays (fixtures `🎯️outcome`). |
| Underlay export | Present | `🚪️io/📤️export/🖇️underlays/`. |
| Document size, outlines, model graph, coverage | Present, not verified | `🧪️tests/🗄️document-size/`, `💡️inferences/🧊️element-solids/🧪️tests/🔷️outlines/`, `🕸️model-graph/`, `📏️authored/🧩️coverage/`. |

**Features in live, not in frozen (layout or real difference, not verified)**

| capability | status in live | evidence |
|---|---|---|
| Import model action (IFC or model JSON replaces document) | WIRED | `✏️editor/🎮️commands/📥️import-model/`. |
| Drawing inference, diagnostics codec | Present | `🚪️io/📐️drawing/`, `🚪️io/📤️export/⚠️diagnostics/`. |
| Serializer folders by artifact (IFC 2x3 and 4, BCF, DWG, XLSX, PDF, glTF, DXF, energy) | Present | `🚪️io/📤️export/🧵️serializers/🗿️artifacts/`. Frozen moved these, so the layout differs. |
| Hubs import and export | Present | `🚪️io/🔀️hubs/`. |

Frozen tree was not modified. No build or test was run in either tree.

## 12. Top 15 gaps (by how often an architect needs them)

| # | gap | status | why it matters |
|---|---|---|---|
| 1 | Underlays: DWG, DXF, PDF, image under the model | MISSING in live (exists in frozen) | Daily use for trace and coordinate. Port from frozen. |
| 2 | Sun study, sun path, shadows | MISSING | Daily in design and permit work. |
| 3 | Duplicate type, and a dedicated type editor | MISSING / PARTIAL | Every wall or door family variant starts from a duplicate. |
| 4 | Material colour and appearance not editable | UNREACHABLE | Stored in schema, not in any field. Blocks visual work. |
| 5 | Hatch patterns for cut and surface fills | MISSING | Needed in every section and sheet. |
| 6 | Load family or library from file | MISSING | Needed for reusing manufacturer families. |
| 7 | Visual styles and photoreal render | PARTIAL / MISSING | Presentation and client review. |
| 8 | Walkthrough or first-person camera | MISSING | Common for presentations and design review. |
| 9 | Units settings (length unit, display precision) | MISSING | Required for each project's unit convention. |
| 10 | Project information beyond name and author | PARTIAL | Title block needs number, address, client, date, status. |
| 11 | New project from template, onboarding, help | MISSING | First-run experience; the examples exist but cannot be opened as templates. |
| 12 | Custom keyboard shortcuts | MISSING | Users switching from Revit or ArchiCAD expect remapping. |
| 13 | CAD layers, object styles, line weights | MISSING | Vectorworks and ArchiCAD users expect layer control. |
| 14 | Conflict handling UI and change history panel | MISSING / PARTIAL | Multi-user work needs a visible conflict list. |
| 15 | English-only fault texts (47 lines) and north arrow, geolocation map | PARTIAL | German users see English on refusals and no north arrow in drawings. |

Report file: `/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/audit-1223-project.md`

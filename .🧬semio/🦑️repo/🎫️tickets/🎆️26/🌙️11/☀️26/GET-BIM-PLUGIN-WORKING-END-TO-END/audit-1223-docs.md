# 📐 BIM documentation feature audit (read-only)

Scope: `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any` (called **A** below). Frozen comparison: `~/.frz/bim-1223e/…/✳️any` (read only, never written).
Status: WIRED = stored and reachable as command, palette, utility or window; PARTIAL = stored or reachable only in part; UNREACHABLE = code exists with no entry point; MISSING = no trace after searching English and folder names.

## Capability table

| Capability | Status | Evidence (relative to A) and what is lacking |
|---|---|---|
| Plan view | WIRED | `✏️editor/🧩️entities/🖼️views/🦀️.rs` (`create_view`, plan of storey); `✏️editor/🎭️modes/✏️edit/🪟️windows/🗺️plan` |
| Ceiling plan | WIRED | `✏️editor/🎮️commands/🔭️create-view/🦀️.rs` `VIEW_KINDS` `ceiling-plan`; `🧬️schema/📸️snapshot/🖼️views/🦀️.rs` (cut 2.1 m) |
| Section | WIRED | `✏️editor/🪛️utilities/🦀️.rs` `draw-section` (annotate group); `✏️editor/🎭️modes/✏️edit/🪟️windows/📐️section` |
| Elevation (single and four-sided `elevations`) | WIRED | `draw-elevation` utility; `create-view` kind `elevations` |
| 3D, orthographic, perspective camera | WIRED | `ViewKind::Orthographic/Perspective`; `🪟️windows/🧊️world`; `ViewCamera` validation in `🧬️schema/📸️snapshot/🖼️views/🦀️.rs` |
| Detail view (crop of a plan/section/elevation, 1:20, fine) | PARTIAL | `✏️editor/🎮️commands/🔭️create-view/🦀️.rs` L42-55 (`detail_of`, crop, `DETAIL_SCALE`). Reachable through the command palette (`✏️editor/📋️manifest/🦀️.rs` L38, `in_palette`), and a plan marker double-click opens it (`🪟️windows/🗺️plan/🔖️markers/🦀️.rs` L75-96). Lacking: no annotate-ribbon callout or detail utility; crop is entered as text (`🧩️entities/🖼️views/🦀️.rs` L93 `x, y → x, y`), no pointer crop; no callout bubble carrying the detail number and sheet reference |
| Drafting view (2D-only, no model) | MISSING | `ViewKind` has six kinds, none drafting (`🧬️schema/📸️snapshot/💠️values/🦀️.rs` L180) |
| Detail lines | MISSING | 0 hits for `detail_line` / `DetailLine` in A |
| Filled regions (user-authored) | MISSING | 0 entity or command hits; the "filled region" matches are comments on automatic poché (`🖌️render/🗺️plan/🦀️.rs` L284) |
| Automatic cut poché (walls, slabs, columns) | WIRED | `🧬️schema/💡️inferences/🗺️plan-linework/` (`members/`), `🖌️render/🗺️plan` |
| Detail components (2D symbols) | MISSING | 0 hits for `detail_component` |
| Insulation (2D batt symbol) | MISSING | "insulation" hits are the 3D thermal material category only |
| Break lines | MISSING | 0 hits for `break_line` |
| Linear / aligned dimension | WIRED | `🧱️entities` `Dimension` (consecutive anchors along `angle`, `lock`); `🪛️utilities/🦀️.rs` `dimension` (annotate) |
| Angular dimension | MISSING | `Dimension` is linear only (struct doc, `🧱️entities/🦀️.rs` L127-150); no angle-between-two-lines kind |
| Radial dimension | MISSING | no radius entity or kind |
| Spot elevation | MISSING | 0 hits for `spot_elev` |
| Spot coordinate | MISSING | 0 hits for `spot_coord` |
| Slope annotation | MISSING | slope exists only as data (`ceiling.slope`, `ramp max_slope`), no annotation entity |
| Element tag (one at a time) | WIRED | `Tag` entity (`🧱️entities/🦀️.rs` L152); `🪛️utilities/🦀️.rs` `tag`; `🧩️entities/🪧️notations` |
| Tag all (categories, bulk) | MISSING | no bulk-tag command found (`tag.?all`, `annotate.?all` 0 hits outside tests) |
| Keynotes | MISSING | 0 hits for `keynote` |
| Text notes | WIRED | `TextNote` entity; `🪛️utilities/🦀️.rs` `text-note` |
| Leaders | WIRED | `Leader` entity (`🧱️entities/🦀️.rs` L178-196); `🪛️utilities/🦀️.rs` `leader` |
| Annotation styles (text height, end marks, units) | WIRED | `AnnotationStyle` (`🧱️entities/🦀️.rs` L198-213) |
| View templates (apply/save a view's graphic settings) | MISSING | `applyTemplate`/`editTemplate` (`🔀️args-bridge`, `✏️editor/🦀️.rs` L200-201) are property-set defaults, not view templates |
| Category visibility per view | PARTIAL | `hidden` list on view (`🧬️schema/📸️snapshot/🖼️views/🦀️.rs` L155, field `hidden` in `🧩️entities/🖼️views/🦀️.rs` L94); category level only |
| Per-element visibility / graphic overrides | MISSING | no element hide/override entity; `setOverride` (`✏️editor/🎮️commands/🎚️set-override`) is family formula only |
| Per-category graphic overrides (colour, line weight) | MISSING | no pen or colour per category on views |
| View filters | MISSING | 0 hits for `view_filter` / `ViewFilter` |
| Line weights and line styles | MISSING | 0 hits for `line_weight`, `LineWeight`, `linestyle`; no pen entity |
| Scale | WIRED | `view.scale` 1..10000 (`🖼️views/🦀️.rs` L158); field `scale` (`🧩️entities/🖼️views/🦀️.rs` L96) |
| Detail level (coarse / medium / fine) | PARTIAL | stored and editable (`🧩️entities/🖼️views/🦀️.rs` L97); effect on drawn linework not traced |
| Section box | PARTIAL | `context.world.section_box` (`🪟️windows/🧊️world`); only tests and config found setting it, no UI command traced |
| Scope box | MISSING | 0 hits for `scope_box` / `ScopeBox` |
| Crop region | PARTIAL | `view.crop` and sheet viewport crop; text entry only (see detail row) |
| View range (top / bottom) | PARTIAL | plan has `cut_height` and `depth` (`view_cut_height`, `🖼️views/🦀️.rs` L22-29); no separate top and bottom range |
| Cut plane height | WIRED | `cut_height` per view or storey |
| Sheets | WIRED | `🧱️entities` `Sheet`; `🪟️windows/📄️sheet`; `🧩️entities/📄️sheets/🦀️.rs` |
| Title blocks | PARTIAL | title-block data are sheet attributes (number, name, paper, drawn-by, checked-by, date); no title-block family or template entity |
| Viewports (place, arrange, scale) | WIRED | `Viewport` entity; `🧵️gestures/🖼️viewports/🦀️.rs` (Arrange, Place) |
| Sheet revision table | PARTIAL | `SheetRevision` (`🧱️entities/🦀️.rs` L464: sheet, number, date); no revision description or issue workflow traced |
| Revision clouds | MISSING | 0 hits for `cloud` in annotation or entity code |
| Print / PDF set | WIRED | `exportSheets` with `pdf`/`svg` (`📋️manifest/🦀️.rs` L86); one PDF page per sheet (`🚪️io/📤️export/📄️sheets/🦀️.rs`); sheet window measure (`🎛️chrome/🦀️.rs` L300) |
| Schedules: presets | PARTIAL | door, window, room, wall, material (and more) in `🧬️schema/📸️snapshot/📋️schedule-kit/🦀️.rs` L89-99; kinds limited to these presets, no open-ended schedule category |
| Schedules: custom columns | WIRED | `🪟️windows/🧮️schedule/✏️edit/🦀️.rs` L46 (`add`) |
| Schedules: filter | WIRED | `ScheduleFilter` entity; `📋️schedules/🦀️.rs` L37 |
| Schedules: sort | WIRED | `ScheduleSort` entity; `📋️schedules/🦀️.rs` L36 |
| Schedules: group | WIRED | `ScheduleGroup` entity; wall preset groups by type (`📋️schedule-kit`) |
| Schedules: totals | WIRED | column `total` flag (`🪟️windows/🧮️schedule/✏️edit/🦀️.rs` L53) |
| Schedules: formulas (calculated columns) | MISSING | columns are field keys only (`📋️schedule-kit`), no formula type |
| Schedules: edit from schedule | WIRED | `🪟️windows/🧮️schedule/✏️edit` |
| Schedules on sheets | WIRED | `Viewport.table` = `TableFrame` (`🧩️entities/📄️sheets`); Place tool handles schedules (`🧵️gestures/🖼️viewports/🦀️.rs` L192-209) |
| Schedules export CSV | WIRED | `exportModel` format `csv` (`🎮️commands/📤️export-model/🦀️.rs` L120); `📊️csv` |
| Quantities / material take-off | WIRED | `🧬️schema/💡️inferences/🧮️quantities`; field-tables length, area, volume, mass (`🧩️entities/🧮️field-tables/🦀️.rs` L332-337) |
| Rooms / spaces (utility) | PARTIAL | space utility `p` (`🪛️utilities/🦀️.rs`); `🏠️spaces` inference; no stored room entity in the entity list (only `SpaceConditions`) |
| Area schemes / area plans | PARTIAL | `AreaScheme` entity exists; no area-plan `ViewKind`; no area-plan view or UI traced |
| Colour-fill legends (room colour by area or type) | MISSING | 0 hits for `colour_fill` / `color_fill` |
| Legends (symbol and key tables) | MISSING | no legend entity; only the energy U-value legend in `🖌️render/🌡️envelope` |
| Underlays (import DWG, PDF or image under a plan) | MISSING (live) | present in frozen tree only: `~/.frz/bim-1223e/…/✳️any/✏️editor/🎮️commands/🖇️underlays` (importUnderlay, opacity, lock, layers, draw order). Live tree: only snap kind "Storey below" hits, not file underlays |

## Frozen-tree delta (not in live)

- Underlay feature (see last row above).
- Frozen lacks live-only `✏️editor/🎮️commands/📥️import-model`, `🚪️io/📐️drawing` (plan linework to DXF/DWG) and `🚪️io/📤️export/⚠️diagnostics`. Live is ahead on these.
- No frozen tree holds detail lines, filled regions, callouts, drafting views, view templates, view filters, line weights, legends, or revision clouds. Nothing to port for those.

## Top 15 gaps (ordered by how often an architect needs them)

1. **Detail lines / 2D drafting view**: no drafting view kind and no detail-line entity. Needed for every construction detail.
2. **Filled regions, detail components, insulation and break lines**: none exist as user-authored 2D elements.
3. **Detail callouts as an annotate tool**: `detail` exists only in the palette (`createView`), with no callout bubble, no pointer crop, and no sheet reference.
4. **Spot elevation and spot coordinate**: missing; needed on every plan and section.
5. **Angular, radial and slope dimensions**: `Dimension` is linear only.
6. **Tag all and keynotes**: no bulk tag command and no keynote system.
7. **View templates**: apply and save graphic settings across views; currently absent.
8. **Per-element visibility and graphic overrides, and view filters**: only category-level hiding exists.
9. **Line weights and line styles (per category and per view)**: absent; plot output cannot follow standard pens.
10. **Revision clouds and revision tags on sheets**: `SheetRevision` is a table only.
11. **Scope boxes, and a section box with a UI command**: scope boxes missing; section box has no traced UI command.
12. **Schedule formulas and calculated columns**: missing; schedule kinds are presets only.
13. **Legends, colour-fill and area plans**: no legend entity, no colour fill, no area-plan view kind.
14. **Underlays (DWG, PDF, image)**: present in the frozen tree, absent from live; architects import these constantly.
15. **Top and bottom view range and title-block family**: view range has only cut height and depth; title blocks are sheet fields, not families.

## Notes

- Searches used English names and folder names over A and the frozen tree. "Tag", "slope", "elevation" and "dimension" hit many unrelated identifiers, so each row was checked against entity, command or utility definitions.
- Status for detail level and section box is PARTIAL because I did not trace the rendering or UI paths beyond their stored fields.
- No source files were edited, no builds or git-modifying commands were run.

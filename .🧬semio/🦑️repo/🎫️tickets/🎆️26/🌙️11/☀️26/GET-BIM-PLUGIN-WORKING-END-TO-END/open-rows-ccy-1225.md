# 🗺️ What a user of the BIM editor still misses, checked against `~/.frz/ccy` (25 December 2026)

Replaces `open-rows-after-ccx-1224.md`. Read from source by search; **nothing below was compiled, run or tried in a browser**, so "reachable" means a command, menu or key leads to written code, not that it works. Without the patches of `rows-ccy-1225.md`.

## Counts

| State | Rows | Numbers |
| --- | --- | --- |
| Written and reachable | 9 | 2, 3, 4, 9, 10, 11, 16, 18, 26 |
| Partly | 6 | 5, 7, 20, 21, 23, 25 |
| Missing | 8 | 8a, 8b, 17, 19, 22, 24, 28, 29 |
| Whole row written but unreachable | 0 | single capabilities inside 7 and 28 are unreachable |

A row can be "reachable" and still have gaps; they are in the last column.

## Sorted by what a daily user misses most

The order is judgement, not measurement. Paths: `E` = `✏️editor`, `S` = `🧬️schema`, `I` = `S/💡️inferences`, `IO` = `🚪️io`, `W` = `E/🎭️modes/✏️edit/🪟️windows`.

| Order | Row | State | How the user reaches what exists | What is missing | Evidence |
| --- | --- | --- | --- | --- | --- |
| 1 | 17 IFC merge under undo, linked models | Missing | `importModel` (command list) replaces the document outside undo; `loadTypes` and `importDxfModel` only add | Merging IFC elements into the open model under undo; linked models | `E/🎮️commands/📥️import-model/🦀️.rs:37-43` |
| 2 | 25 Visual styles, walkthrough | Partly | 3D window options: view graphics, projection, shadows | Wireframe, hidden line, realistic, a style stored on the view, walk camera | `E/🎛️chrome/🦀️.rs:312,343` |
| 3 | 7 Detailing | Partly | Line, region, insulation, break line: `alt+w`, `alt+y`, `shift+7`, `shift+9`; properties for pattern, width, size | Region holes and arcs (stored, no way to draw), region colour and line style (stored, not drawn), options bar | `E/🧵️gestures/📏️annotate/🖊️drafted/🦀️.rs:47-129` |
| 4 | 8b Right-turning U stair | Missing | Left-turning: `T`, shape U-turn | A turn field, layout, winders, IFC; the tool shows a turn option the U stair ignores; mirroring a U stair is refused | `S/📸️snapshot/💠️values/🦀️.rs:444` |
| 5 | 21 Language leftovers | Partly | Project language names unnamed items in tags and tables | Decimal points on a German drawing (closed by `rows-6`), English presence action names | `I/🪧️annotation-layout/🦀️.rs:194`; `E/👥️presence/🦀️.rs:197` |
| 6 | 23 MEP fittings | Partly | `Shift+M` draws runs with mitred bends | Elbow as an object, tee, transition | `E/🧵️gestures/🌀️route/🦀️.rs:81` |
| 7 | 5 Terrain, scope box, revision cloud | Partly | Scope box: `e`, `q`, `k`, `shift+k`; grips for cloud corners and terrain points | Move/rotate/mirror/copy of clouds and whole terrain; **their menu entries and keys do nothing** | `S/🧬️mutations/🧙️modify/🗺️map/🦀️.rs:264-323` |
| 8 | 19 Help and onboarding | Missing | Status line shows the armed tool, its next step and keys | Help content, guided tour | `E/📌️panels/` has no help panel |
| 9 | 24 Model lines, masses | Missing | none | Both | no type or command found |
| 10 | 29 Point clouds | Missing | none | Everything (matters for renovation work) | no reference in the plugin |
| 11 | 22 Stacked walls | Missing | Separate walls with base offset and top constraint | A wall type with vertical segments | `S/📸️snapshot/🧱️entities/🏗️construction/🦀️.rs:43` |
| 12 | 20 IFC hatches and foreign terrain | Partly | Own hatches and terrain round-trip through this exporter | `IfcFillAreaStyle` both ways; terrain of other tools is reported or dropped | `IO/📥️import/🏗️ifc/🌊️stream/🦀️.rs:21` |
| 13 | 2 Wall profile | Reachable | Section or elevation, `mod+alt+p`; properties field `profile` | Curved walls, vertex grips; refused on attached walls | `E/🦀️.rs:197` |
| 14 | 11 Colour fill, legends, area plans | Reachable | View properties; `createView` kind area plan | Own colours, placing the legend; no button for the first area scheme | `E/🧩️entities/🖼️views/🦀️.rs:154` |
| 15 | 16 DXF model import | Reachable | `importDxfModel`, `mod+alt+i` (may open developer tools in a browser on macOS, untested) | No button; ASCII only; curves, single wall lines and heights skipped | `E/🦀️.rs:240` |
| 16 | 8a Fillet of curved members | Missing | Straight walls and beams: `Alt+F` | Arc fillets | `E/🧵️gestures/🪃️fillet/🦀️.rs:181` |
| 17 | 28 gbXML, glTF, CSV import | Missing | export only | All three; mesh and model hubs have no BIM entry point | `IO/🦀️.rs:60` |
| 18 | 10 History panel, conflicts | Reachable | History panel tab; Settings > Conflicts | Empty state reads "unavailable" | framework `📌️ChromePanels` |
| 19 | 18 Sun | Reachable | 3D window "Sun study", sun path and shadow toggles | Shadows only on ground and plan; no sun in the viewer plan | `E/🎛️chrome/🦀️.rs:299-314` |
| 20 | 9 Large coordinates | Reachable | automatic | Needs a visual check | `I/🧊️element-solids/⚓️rebase/🦀️.rs:71` |
| 21 | 4 View graphics in 3D | Reachable | 3D window "View graphics" | No Hide/Halftone in the 3D context menu | `W/🧊️world/🦀️.rs:137` |
| 22 | 3 Calculated schedule columns | Reachable | Schedule definition editor, formula row | nothing found | `W/🧮️schedule/🦀️.rs:355` |
| 23 | 26 Custom shortcuts | Reachable | Settings > Hotkeys, `?` | checked in the React shell only | framework `⌨️settings-keybindings` |

## Rows handled by patches beside `ccy`

1, 6, 12, 13, 14, 15 and 27: most existed already; the patches fill gaps (`rows-ccy-1225.md` lists them and what stays open). Not applied, not compiled.

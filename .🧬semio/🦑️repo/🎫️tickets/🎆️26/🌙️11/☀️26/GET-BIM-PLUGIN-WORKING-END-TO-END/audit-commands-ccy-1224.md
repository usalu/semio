# 🔎️ Editor commands of ccy: confirmed gaps (2026-12-24)

Merged from `audit-commands-ccy-part1.md` to `part4.md`, each row checked against the source (read only). Criteria: a reachable with real choices, b EN+DE, c undo name, d refusal message, e same words. Size: S a few lines, L more.

Paths: `E` = `~/.frz/ccy/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/`, `S` = `E/../`. `M` = `E📋️manifest/🦀️.rs`, `G` = `E🎮️commands/`, `CL`, `FL`, `RL`, `ML` = `E🗣️terminology/{🎮️command-and-argument,⚠️fault-and-utility,🔍️review-and-schedule,🏠️model-and-window}-labels/🦀️.rs`. A file under `G` is `<folder>/🦀️.rs`.

| command(s) | criterion | gap | file:line | fix | size |
|---|---|---|---|---|---|
| setField, setView, setToolOption, editFamily, editSchedule | a | field, tool, option, part and op are free text although each is a closed set (the set depends on the kind, tool or part) | M:47-51 | select arguments filled from the field, view, tool and edit tables; dependent choices follow the earlier argument; `key` stays text only where it names a new thing | L |
| setGraphic, viewTemplate, viewFilter, drawingStyle, viewClash, editTemplate, editClassification | a | op, field, scope, kind and mode are free text over closed sets | M:55-58,69,75-76; G`🎨️view-graphics`:102,217,280,313; G`🤝️coordinate`:135; G`🧮️edit-template`:45 | select arguments with EN+DE options | L |
| setOverride, removeProperty, toggleUnderlayLayer | a | name, pset/property and layer must match existing names exactly, which are never offered | M:54,67; G`🖇️underlays/📋️arguments`:42 | offer the family's parameters, the selection's properties and the drawing's layers | L |
| searchFamilies | a | category is free text compared with the Rust Debug name, so only internal English names such as `wall` match | M:53; G`🪑️browse-families`:85-86 | select of categories with EN+DE labels | S |
| setUnderlayOpacity | a | percent is a free text field | G`🖇️underlays/📋️arguments`:40 | number argument, 5 to 100 | S |
| exportModel, exportSheets | a, b | format choices show raw ids (`ifc2x3`, `cobie`, `pdf`), although `export_*` labels exist for the window menu | M:34,119-120; CL:310-326 | pass the localized labels to the choices (add one for PDF) | S |
| flipWalls, flipOpenings, tagUntagged, removeFromGroup, toggleUnderlayVisible, toggleUnderlayLocked, toggleUnderlayLayer, setUnderlayOpacity (and renameEntity, any other one-operation command) | c | an edit of one operation is named by its mutation leaf, not the command: internal ids show (`Change underlay "<id>"`) or the wording is generic ("Edit group") | 🧰️framework `…/🔌️plugin/🧵️instance/👷️jobs/📥️staging/📨️dispatch/🦀️.rs`:165; S`🧬️schema/🧬️mutations/{🎚️set-underlay:57, 🪞️flip-wall:21, 🕹️set-opening:41, 🔖️create-tag:22, 👪️set-group:27}` | name the row by the command's verb label (optionally with entity names); leaf labels stay for the per-mutation rows | L |
| pinElements, unpinElements, setProperty, setClassification, applyTemplate, applyConditions, clearConditions, placeElements, captureViewpoint, setOverride, groupSelection, setUnderlayOpacity, raiseUnderlay, lowerUnderlay | d | nothing to change returns an empty result with no message (`joinWalls` does refuse with `bim.join.unchanged`) | G`📌️pin-elements`:57,64; `🧾️set-property`:51; `🗂️set-classification`:40; `🧰️apply-template`:42; `🌡️conditions`:74,83; `📍️place-elements`:43; `🤝️coordinate`:192; `🎚️set-override`:51; `👪️groups`:90; `🖇️underlays`:352 | one shared "nothing to change" refusal (EN+DE) | S |
| selectPlaced, selectSimilar | d | finding nothing answers "There is nothing to copy or paste" | G`📋️clipboard-actions`:79-82; FL:246 | own "nothing to select" code and notice | S |
| leaveGroup | d | with no group entered it says "No selected element belongs to a group" | G`👪️groups`:131; FL:267 | own "no group is open" notice | S |
| tagUntagged | d | categories with no (visible, taggable) element answer "already tagged" | G`🔖️tag-untagged`:98; FL:270 | separate "nothing to tag" notice | S |
| setUnderlayOpacity, toggleUnderlayLayer | d | a bad percent and an unknown layer share "This value does not fit the underlay." | G`🖇️underlays`:357,397-398; FL:346 | two notices, one naming the range, one the missing layer | S |
| setField | d | the localized parse cause is computed, but the notice shown is the generic "value is not valid" | G`🩹️set-field`:91-98; FL:46 | give each parse cause its own notice code, or let the notice carry the cause | L |
| editSchedule | d | different causes (column added twice, bad filter index, unknown op) all give "The schedule edit is not valid." | E`🎭️modes/✏️edit/🪟️windows/🧮️schedule/✏️edit/🦀️.rs`:82-160; FL:32 | one code and notice per cause | S |
| all `arm*` describes (about 65) | e | EN says "utility", the label says "Tool" (DE says Werkzeug in both) | CL:74-240 (e.g. 99-100); FL:506 | "Arms the … tool" | L |
| armSupport, armLoadPoint, armLoadLine, armLoadArea, armViewport, armCalibrateUnderlay, armMoveUnderlay | e | labels do not follow "X Tool" / "X-Werkzeug" ("Place support", "Arm Place View", "Move Underlay") | ML:10-16; RL:162,164,235 | rename to the common pattern | S |
| armOffset, armTrim, armExtend | e | palette "Offset Tool" does not name the wall, ribbon says "Offset wall" (DE likewise) | CL:176-180; FL:384-386 | "Offset Wall Tool" and so on | S |
| armMirror, gestureMirror | e | two commands share the EN label "Mirror Tool" | CL:170,393 | gesture: "Mirror Preview" / "Vorschau spiegeln" | S |
| armSweep, armWallProfile | e | both are "Wandprofil-Werkzeug" in DE | FL:505-506; CL:233 | sweep: "Wandleisten-Werkzeug" | S |
| armMove, armRotate | e | ribbon groups them under "select", the menu category under "transform" | E`🪛️utilities/🦀️.rs`:57-58; M:141 | move the utilities to the modify group | S |
| arm dimension, spot, detail, callout describes (12) | e | DE "angesprochenen Fenster", elsewhere "adressierten" (12 against 57 uses) | CL:74-96 (even lines) | "adressierten" | S |
| newFromTemplate, loadTypes, importDxfModel | b, e | EN and DE write "Mod+" instead of Ctrl/Cmd and Strg/Befehl | CL:341,343,365 | "Ctrl/Cmd", "Strg/Befehl" | S |
| armWallProfile, gestureQuarter, armRamp | e | DE key spelled "Strg/Cmd", "Strg", "Shift" instead of "Strg/Befehl", "Umschalt" | CL:234,392,134 | one spelling | S |
| armComponent, armRoute, armCopy, armPaste, leaveGroup, engagement and surface describes | b, e | DE keeps "Escape" and "Enter", while "Eingabetaste" and "Rücktaste" are used elsewhere | CL:136,138,169,197,223; FL:561-565; RL:190 | "Esc", "Eingabetaste" | S |
| flipWalls, flipOpenings | e | EN "Flip" is DE "wenden" and "spiegeln" | CL:194,249 | one DE verb | S |
| setField | e | command "Set Field", its argument "Parameter" | CL:46,294 | "Set Parameter" | S |
| renameEntity | e | command "Entity"/"Bauteil", undo "element"/"Element" | CL:44; S`🧬️schema/🧬️mutations/🪪️rename-element/🦠️mutation/🦀️.rs`:22 | "Element" / "Bauteil" in both | S |
| placeElements | e | DE label "Elemente", its describe "Bauteile" | CL:277-278 | "Bauteile platzieren" | S |
| setGraphic, halftoneInView | e | halftone is "Halbton" in one place and "gerastert" in the other | CL:418,421-422; FL:62 | "als Halbton darstellen" | S |
| attachWalls | b, e | label names only the roof; it also attaches to slabs and ceilings | FL:507-508 | "Attach Wall Tops" / "Wandoberkanten anbinden" | S |
| attachWallBases | e | "Attach Base To Slab" capitalises "To" | CL:245 | "Attach Base to Slab" | S |
| applyConditions, clearConditions | e | descriptions omit the bound keys Shift+H and Alt+H, which sibling commands state | RL:469,471; M:148 | add the keys | S |

## Rejected

- Pointer commands (`canvasPointer*`, `canvasDoubleClick`, `worldPointer*`) and `engagementSubmit` not in the palette: pointer and typed-line input, excluded on purpose (`POINTER_COMMAND_IDS`).
- Title Case command label against sentence case ribbon label (`armSplitWall`, `armSlabWalls`, `armCeilingSpace`, `armArrayRadial`, `armDimensionAngle`, `armSplit`, `armCopy`): a consistent convention between the two label kinds.
- `setView` and `setToolOption` notices that do not name the value: the select arguments of row 1 remove the way to type a wrong one.
- `analyseModel` notice without the cause: an internal inference error the user cannot act on; the notice says what failed.
- `setGraphic` "Set Graphics in View" against "… in This View": it takes any view or template, so "This View" would be wrong.
- The DE "Strg/Cmd+Alt+P" row as a separate finding: merged into the key spelling row.
- Part 4's "all codes have notices" and part 2's 31-command list: not gaps and a duplicate of the part 1 "utility" row.

## Fixed (2026-12-24, size S rows; not compiled, no test run)

- searchFamilies: Fixed. `category` is a select (`all` + eight placeable categories, EN+DE); the command reads `all` as every category.
- setUnderlayOpacity argument: Fixed. Number argument 5 to 100.
- exportModel, exportSheets choices: Fixed. Localized words per format (`model_format_label`, `sheet_format_label`).
- Nothing to change: Fixed. One refusal `bim.edit.unchanged` (`kit::unchanged`) for every command of the row; also lowering or raising an underlay at the end of the stack.
- selectPlaced, selectSimilar: Fixed. `bim.selection.nothing`.
- leaveGroup: Fixed. `bim.group.none-entered`.
- tagUntagged: Fixed. `bim.tag.nothing` when no element of the categories can carry a tag.
- setUnderlayOpacity, toggleUnderlayLayer notices: Fixed. `bim.underlay.opacity-range`, `bim.underlay.layer-missing`; `bim.underlay.invalid` stays for a broken file-choice payload.
- editSchedule: Fixed. `bim.schedule.entry-repeated`, `entry-missing`, `op-unknown`; `edit-invalid` removed.
- armSupport … armMoveUnderlay labels: Fixed. "X Tool" / "X-Werkzeug".
- armOffset, armTrim, armExtend: Fixed. "Offset/Trim/Extend Wall Tool", "Wandversatz-/Wandkürzen-/Wandverlängern-Werkzeug".
- gestureMirror: Fixed. "Mirror Preview" / "Vorschau spiegeln".
- armSweep: Fixed. "Wandleisten-Werkzeug", ribbon "Wandleiste". Open: the element noun (outliner, diagnostics, history rows) is still "Wandprofil".
- armMove, armRotate: Fixed. Ribbon group `modify`.
- "angesprochenen": Fixed. "adressierten".
- "Mod+" and key spellings: Fixed. "Ctrl/Cmd" / "Strg/Befehl", "Umschalt".
- "Escape", "Enter": Fixed. "Esc", "Eingabetaste".
- Flip: Fixed. DE "wenden" everywhere, the `set-opening` field labels included.
- setField, renameEntity, placeElements, halftone, attachWalls, attachWallBases, conditions keys: Fixed as proposed (rename history row "Bauteil … umbenennen").

## Second reading (2026-12-24, no cargo, no builds)

- Leftover closed: the wall sweep element is "Wandleiste" / "Wandleisten" in outliner kind and group, diagnostics, history rows, element names, export notes and their fixture, mutation schemas and the outliner test. The wall profile edit keeps "Wandprofil".
- Checked: new refusal codes have a notice and, except `bim.underlay.*` (own table, as before), a fixture row; `🧪️tests/📣️fault-notices/🐍️.py` passes; no duplicate or missing label field in the BIM terminology for the manifest and notice tables; export format matches cover `FORMATS`; the underlay bridge turns the numeric `value` into the payload string; no test still expects a removed refusal code.
- `rustfmt --check --edition 2021` as parse check over the 338 `.rs` files of the plugin that differ from ccx: no parse errors.
- Not touched: `🌎️hub/🧩️compositions/🏙️bim/🧩️component/🔣️.json` (generated) still carries "Wandprofil" for the sweep until the component is described again.

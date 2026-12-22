# 🖱️ BIM editor: interaction quality audit

Read-only, judged from code. Nothing was built or run, so runtime behaviour is inferred. Verdicts: **works** / **flaw** (works with a flaw) / **missing**.

Path roots:
- `S` = `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any`
- `E` = `S/✏️editor`, `G` = `E/🧵️gestures`
- `R` = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements`

## Three defects to fix before anything else

1. **3D picking and drawing hit world z=0, not the storey.** `raycastGroundPoint` intersects axis 2 at 0 (`R/🌐️World3dHost/🎯️marquee-and-bridges/🟦️.tsx:767-770`). Every armed 3D tool uses it (`R/🌐️World3dHost/👆️pointer-and-drop/🔶️active-utility/🟦️.ts:93-105,139-141`), while the preview is drawn at storey elevation + 0.02 (`E/🎭️modes/✏️edit/🪟️windows/🧊️world/🦀️.rs:139,151-154`). On any storey whose elevation is not 0, what is committed is offset from where the pointer is.
2. **Escape disarms the tool before the gesture sees it.** `R/🏛️ShellHost/📤️document-transfer-tabs/🔸️document-transfer-ref/🟦️.tsx:89-94` clears the window's utility and returns, so `escape -> canvasEscape` (`G/🦀️.rs:35`) is not reached while a tool is armed and the canvas has focus. It only works from the typed-entry field (`E/🎛️chrome/🦀️.rs:66`).
3. **Backspace during a wall chain deletes the previous selection.** Delete first offers `GestureKey::Back` to the tool (`E/🎮️commands/🗑️delete-selection/🦀️.rs:120-126`), but `Chain` implements no `key()` (`G/🧱️chain/🦀️.rs:244-264`), so the command deletes `ctx.selected`. A written wall is not selected by the gesture (`G/🧭️session/🦀️.rs:275-277`), so the target is whatever was selected before the tool was armed.

## 1. Drawing a chain of walls

| Step | Verdict | Evidence |
|---|---|---|
| Preview while moving | flaw | `Move` snaps and stores the hit (`G/🧱️chain/🦀️.rs:251-254`); the ghost is one centreline without wall thickness (`:266-285`). |
| Snapping | flaw | Endpoint, intersection, midpoint, grid, edge, orthogonal, free (`G/🧲️snap/🦀️.rs:22`), 10 px (`G/🧭️session/🦀️.rs:223`). Marker shape only, no name (`:288`). Sources are walls, curtain walls, columns, beams, slab/roof corners, stair start, grids (`G/🧲️snap/🦀️.rs:99`). No wall faces, openings, perpendicular, extension or storey-below underlay. No snap toggle. |
| Angle lock | flaw | Shift locks to 45 degree steps (`G/🧲️snap/🦀️.rs:363-391`); endpoint/intersection override it. No free angle lock. |
| Typed length/angle | works, with limits | `x,y`, `@dx,dy`, `len<deg`, bare length toward the pointer (`G/⌨️typed/🦀️.rs:36-66`). Printable keys are routed into the field without clicking it (`🧰️framework/🔨️modules/🖱️ui/🧱️elements/🔍️WindowSearch/🟦️.tsx:278-288`). Metres and degrees only, no expressions, no angle-only lock. |
| Live numbers | flaw | Length only, two decimals, no angle (`G/🧱️chain/🦀️.rs:271,280`). |
| Close loop | works | First point is an extra snap candidate (`:141-142`); closes after 2 or more segments (`:207-209`). |
| Enter / double click | works | `Finish` ends the chain and keeps the tool (`:257,215-225`; `E/🎮️commands/✅️canvas-commit-draft/🦀️.rs`). |
| Escape | flaw | Defect 2. |
| Backspace | missing | Defect 3. |
| Keep tool armed | works | Anchor advances (`:210-212`). |
| Wall options | missing | Location line, base offset and top are fixed: centre, 0, storey top (`:63-69`). |

## 2. Selecting

| Item | Verdict | Evidence |
|---|---|---|
| Click | works | 8 px (`G/🎯️select/🦀️.rs:216-223`, `G/🧭️session/🦀️.rs:225`). In the 3D window picking is the host's. World tolerance is a fixed metre value per pixel (`G/🦀️.rs:370`), so it does not follow 3D zoom. |
| Add / remove | works | Shift adds, Ctrl/Meta removes, both toggle (`G/🧭️session/🦀️.rs:37-46`). |
| Press on one of several selected | flaw | `replace` collapses the set at press (`G/🎯️select/🦀️.rs:223`), so a multi-selection cannot be grabbed. |
| Window vs crossing box | flaw | Direction decides (`:172`), but it tests bounding boxes of linework (`:175`), which is wrong for diagonal walls, and both directions draw identically (`:320-322`). |
| Cycling overlaps | missing | `grep -rniE "cycle\|overlapp" G` finds only polygon iteration and component-family Tab cycling. |
| Select all | flaw, risky | `mod+a` selects all nodes of each domain's active granularity, default the first declared (`🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🖼️render/📥️staging/🧭️interaction/🦀️.rs:485-503`). Declaration order follows `ENTITIES` (`E/🕹️interaction/🦀️.rs:40-55`), so this is option groups for elements and families for the library, not walls. A following Delete targets those. Not run; a reserved select-all job may be the live path. |
| Select all of a type / similar | missing | `grep -rn "selectSimilar\|select_all_of\|same type\|select_type" E`: no result. |
| Hover | plan: missing; 3D: works | The plan draws hover ids (`E/🎭️modes/✏️edit/🪟️windows/🗺️plan/🦀️.rs:101-120`), but `grep "interactionHover\|setHover" R/📐️Canvas2dHost` finds nothing and `Select` ignores idle moves (`G/🎯️select/🦀️.rs:303`). |

## 3. Move, rotate, mirror, copy

| Item | Verdict | Evidence |
|---|---|---|
| Drag selection in Select tool | missing | Only openings slide (`G/🎯️select/🦀️.rs:220-222`). Moving needs `e`. |
| Move | flaw | Press-drag or click-click, base point, snapped, ghost, length label, tool stays armed (`G/🚚️transform/🦀️.rs:98-133,174-201`). No outline before the base point (`:194`). No Ctrl-to-copy. |
| Typed distance | works | Through the same typed line; direction from the pointer. |
| Rotate | flaw | Pivot, reference, target. Shift quantises 15 degrees only at commit (`:127`); preview passes `false` (`:208`), so it shows a different angle from what is written. No typed angle. |
| Mirror | flaw | Moves originals by default, Ctrl copies (`G/👯️duplicate/🦀️.rs:192`). Revit copies by default. |
| Copy | flaw | One copy, then reset (`:187`); no repeat-placing. |
| Arrays | works / flaw | Ghosts capped at 16 (`:27`). Radial preview ignores Shift (`:251` vs `:204`). |
| In 3D | flaw | Click-click only: there is no `worldPointerUp` command (`ls E/🎮️commands`), moves carry no modifiers (`R/.../🔶️active-utility/🟦️.ts:69`), labels are dropped (`E/.../🧊️world/🦀️.rs:166`), picking goes through the ground point (defect 1), so clicking a wall face picks what lies behind it on the plane. No gumball (`grep -rn gumball E`: none). Ghosts come from the storey's plan linework only (`G/🚚️transform/🦀️.rs:147`). |

## 4. Reshaping by handles

- **Flaw.** Handles appear only for exactly one selected element: wall ends and curve point, slab/roof corners, MEP route vertices (`G/🎯️select/🦀️.rs:64-85,193-215`).
- Hit radius 12 px is good (`:194,205`); the dot is 10 px (`G/🫧️overlay/🦀️.rs`, `MARKER_PIXELS = 5`) and has no hover state.
- **Missing:** edge drag, add/remove vertex, slab holes, opening width grips, handles for ceiling, railing, ramp, beam, curtain wall, grid, column (only the three handle providers above exist).
- The vertex preview closes a straight ring and ignores arc bulges (`:331-338`).
- The 3D window has no handles; section offers storey height (`:184-191`).

## 5. Doors and windows

| Item | Verdict | Evidence |
|---|---|---|
| Place | flaw | Host search, fitted offset, valid/warning ghost, localized refusal (`G/🪟️opening/🦀️.rs:146-193`). Ghost is the cut rectangle only: no swing, no distances to wall ends or neighbours. |
| Exact position | missing | No key handling and no dimension input; the typed line only gives an absolute point. |
| Facing | flaw | From the pointer side (`:151`). |
| Hand flip | flaw | Always `flip_hand: false` (`:151`). After placement only free-text property fields (`E/🧩️entities/🧮️field-tables/🦀️.rs:166-167`); no key or command (`grep -rn flip E/🎮️commands` finds only `flipWalls`). |
| Slide along / re-host | flaw | Works by drag (`G/🎯️select/🦀️.rs:270-273`); a non-fitting release does nothing and says nothing (`:272`). |

## 6. Undo, clipboard, delete

- **Undo/redo: works.** `mod+z`, `mod+shift+z` (`E/📋️manifest/🦀️.rs:71`). A gesture writes one row per advance, so each wall segment is one step, which is what users expect.
- **Clipboard: missing.** The shell injects `mod+c/x/v`, but `grep -rnE "copy_fragment|paste_operations|cut_operations|clipboard_media_type" ✏️s/🔌️plugins/🏙️bim` is empty, so the defaults answer "empty selection" or no media type (`🧰️framework/.../✏️artifact-editor-trait/🦀️.rs:408-416`). Consequently there is no paste to another storey.
- **To another storey:** `alt+up/down` **moves** (`E/🎮️commands/🪜️move-storey/🦀️.rs:1-2`). No copy to storey.
- **Delete: works**, one row; very large selections take several presses (`E/🎮️commands/🗑️delete-selection/🦀️.rs:4-5`).

## 7. Storey, visibility, section, zoom

| Item | Verdict | Evidence |
|---|---|---|
| Switch storey | flaw | Toolbar `view` select (`E/🎛️chrome/🦀️.rs:118`); no key. `alt+up/down`, which reads like level switching, moves elements. |
| Which storey 3D draws on | flaw | Isolated, else the lowest (`E/.../🧊️world/🦀️.rs:269-271`). |
| Isolate / hide elements | missing | Only storeys, phase, options, worksets (`E/🎮️commands/🪟️set-view/🦀️.rs:63-108`). `isolated_elements` is fed by clash viewing only (`E/🎮️commands/🤝️coordinate`). Plan has no hide/isolate. |
| Section box | flaw | One axis plane with a number field; a box only around a clash. No draggable faces. |
| Zoom to selection / fit | missing | `grep -rn "frameSelection\|zoomToSelection\|fit.*selection" R` found no canvas action; same over E. Framing is automatic until the user navigates. |
| Pan / zoom | flaw | Cursor-anchored wheel zoom; pan needs the middle button, since BIM's meta record sets neither `leftDragPans` nor `rightDragPans` (`E/🧰️kit/🦀️.rs:213-215`, `R/📐️Canvas2dHost/🗂️layers-session/🟦️.ts:489-504`). Trackpad users are stuck with zoom only. |

## 8. Finding tools and feedback

- **Toolbar: works.** About 48 utilities in groups with icons and labels (`E/🪛️utilities/🦀️.rs`).
- **Shortcuts: works**, single letters; chords for commands (`E/📋️manifest/🦀️.rs:71`).
- **Tooltips: flaw.** Title is the label only, no shortcut (`R/🎛️UtilityTree/🟦️.tsx:237-238`).
- **Command palette: flaw.** Commands are listed, but several ask for raw ids or field names (`E/📋️manifest/🦀️.rs:31`, `bim_action_args`).
- **Context menu: missing.** No `context_menu` in the BIM app (grep over E); the default is empty (`🧰️framework/.../🔌️app/🦀️.rs:685`) and the canvas sends no hits.
- **Prompts: missing.** Status shows storey and counts (`E/🎛️chrome/🦀️.rs:33`), never "click the next point". The entry placeholder documents the grammar.
- **Refusals: flaw.** Localized notices exist (`E/📢️fault-notices/🦀️.rs:75-78`), but one generic "overlaps or leaves its host" covers every rejection, walls get no invalid preview, and some gestures fail silently (section 5).

## Ranked improvements

Size is relative: S a local change, M several files or one new behaviour, L schema or many element kinds. "Fw" = needs framework changes.

| # | Improvement | Files | Size | Fw |
|---|---|---|---|---|
| 1 | 3D pointer on the active storey's elevation; tolerance from camera distance | `R/🌐️World3dHost/{🎯️marquee-and-bridges,👆️pointer-and-drop}`, `E/.../🧊️world`, `G/🦀️.rs` | M | yes |
| 2 | Escape goes to the running gesture first, second Escape disarms; Backspace removes the last chain point and never deletes while a tool is armed | ShellHost keydown, `G/🧱️chain`, `E/🎮️commands/🗑️delete-selection` | S | yes |
| 3 | `mod+a` selects placed elements on the active storey; add "select all of type" | `E/🕹️interaction`, framework `SelectAll` scope, new command | S | yes |
| 4 | Drag the selection to move it in Select (Ctrl copies); pressing a selected element keeps the set | `G/🎯️select`, `G/🚚️transform` | M | no |
| 5 | Live dimensions: length and angle; opening distances to wall ends, editable by typing; typed rotate angle | `G/{🧱️chain,🪟️opening,🚚️transform,⌨️typed,🫧️overlay}` | M | no |
| 6 | Plan hover highlight and Tab cycling of overlaps | `R/📐️Canvas2dHost`, `G/🎯️select`, `E/.../🗺️plan` | M | yes |
| 7 | Clipboard with paste in place onto chosen storeys | `E/🖥️play-app`, a copy mutation carrying a target storey in `S/🧬️schema` | L | no |
| 8 | Pan by right-drag/space-drag and trackpad; zoom to selection and fit | `E/🧰️kit`, canvas renderer, new command | M | yes |
| 9 | Snaps: wall faces, perpendicular, extension, openings, storey below; named marker; toggles | `G/🧲️snap`, `G/🫧️overlay`, chrome | M | no |
| 10 | Flip hand/facing by Space while placing and on selection | `G/🪟️opening`, new command, `E/📋️manifest` | S | no |
| 11 | Isolate/hide selected elements in plan and 3D; storey up/down view keys | `E/🎮️commands/🪟️set-view`, window configs, `E/📋️manifest` | M | no |
| 12 | 3D parity: press-drag, modifiers on move, labels, preview styles | `E/🎮️commands`, `E/.../🧊️world`, World3dHost | M | yes |
| 13 | Honest previews: rotate and radial Shift, crossing box styling and true-geometry test | `G/{🚚️transform,👯️duplicate,🎯️select}` | S | no |
| 14 | Status-line tool prompts, specific refusal reasons, notice on failed slide, shortcuts in tooltips | `E/🎛️chrome`, `E/🗣️terminology`, `G/🎯️select`, `R/🎛️UtilityTree` | S | tooltips only |
| 15 | Context menu with move, copy, mirror, flip, isolate, select similar | `E/🖥️play-app`, `R/📐️Canvas2dHost/🟠️context-menu` (send hits) | M | yes |
| 16 | Wall options: location line, height, offset while drawing | `G/🧱️chain`, `E/🎛️chrome` | S | no |
| 17 | Edge drag, add/remove vertex, holes, handles for the other kinds | `G/🎯️select`, `G/🫧️overlay` | L | no |
| 18 | Mirror copies by default; Copy repeats until Escape | `G/👯️duplicate` | S | no |

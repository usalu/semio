# 🧭️ generation3d command coverage (editor and viewer3d)

Read on 2026-12-23. Base: live tree (stack A) plus the whole stack B list of `generation3d-next/apply-b.sh`. **Nothing compiled, no cargo, no journey run**: every statement about behaviour is from reading code. The TypeScript oracles added by 304–307 were run under Node with a `bun:test` shim (bun is not on this shell's PATH) and pass.

## Patches (add to stack B in this order; `apply-b.sh` not edited)

| patch | fixes |
|---|---|
| `304-generation-capacity` | add/remove/rename/update/select generation refused above 30 widgets |
| `305-command-arguments` | palette ran id/value commands with empty or zero values; data streams listed in the palette |
| `306-graph-authoring-and-clipboard` | duplicate, rename, group, ungroup, reconnect, wire-drop insert, insert/edit inside a cluster, paste, copy/cut/paste |
| `307-document-picker` | no way to open a `.txt`/`.json` generator document after `301` |

Stack B plus 304–307 applies with `patch -p1 -F0 -E` (28 patches, scratch copy).

## How to read the table

- **Keys**: chords the app declares. `ws` = window-scoped. `(fw)` = minted by the framework (not checked here).
- **Reach**: P = command palette (state **after** the patches), M = context menu, W = window control (graph, gumball, measure), Pn = panel, N = navbar/shell, H = hidden/host only.
- **Route**: `ret` = retained bounded factory (`✏️editor/🔺️retained-reduce…`), `prev` = `Generation3dPreviewCommandWork`, `flow` = flow-eval factories, `io` = document-io factory, `fw` = framework reserved.
- **Proof**: U = Rust law in the command's `🧪️tests`, S = shared editor laws (`✏️editor/🧪️tests`, `🧪️tests/🔬️editor-routes`), J = journey under `🧭️journeys/🧊️generation3d`. `–` = none found.

## Editor

| command | label en / de | keys | reach | route | proof | state |
|---|---|---|---|---|---|---|
| nodeGraphEdit: connect, disconnect, insert port, delete, move, slider, typed input (`setNodeParam`) | Edit Graph / Graph bearbeiten | – | W (306 removes the empty palette row) | ret | U; J build, graph-gestures (disconnect, undo, keyboard nudge) | works; input **reset** refused (`✏️node-graph-edit/🦀️.rs:60`) |
| nodeGraphEdit: duplicate, rename, group, ungroup, reconnect, insert, insert wired, paste, edits inside a cluster | same | – | W | ret | U (306, fixture `🧫️graph-authoring`, `graphlib` oracle) | **was refused** (`:60`), path dropped (`🎮️dispatch/🦀️.rs:115`); fixed 306; no journey |
| copy / cut / paste | framework labels | mod+c/x/v (fw) | M, keys | fw | U (306, `🧫️clipboard`) | **was absent** (no `clipboard_media_type` in `🪟️artifact-editor-impl`); fixed 306; no journey |
| addWidget | Add Widget / Element hinzufügen | – | P, M, Pn catalogue, inspector | ret | U; J build, catalogue-measure | 305 declares `x`,`y`; operator is still free text in the palette |
| removeWidget | Remove Widget / Element entfernen | – | P, M | ret | S | widget is a raw id field |
| deleteSelection | Delete Selection / Auswahl löschen | delete, backspace | P, M, keys | ret | S; J delete-undo-redo | works |
| setWidgetInput | Edit Widget Input / Elementeingabe bearbeiten | – | P, Pn inspector | ret | U; J build-value, edit | works |
| patchFlowWidgets | Patch Flow Widgets / Flow-Elemente aktualisieren | – | P, M, Pn | ret | U; J edit | **no arguments declared**; fixed 305 |
| reorganize | Reorganize / Neu anordnen | mod+alt+l | P, M | ret | U (graph editor) | works; no journey |
| translateSelection | Translate Selection / Auswahl verschieben | – | P, M, W gumball | ret | U; J transform-move | palette sent 0/0/0; fixed 305 |
| rotateSelection | Rotate Selection / Auswahl drehen | – | P, M, W gumball | ret | U; J transform-rotate | palette sent angle 0; fixed 305 |
| scaleSelection | Scale Selection / Auswahl skalieren | – | P, M, W gumball | ret | U; J transform-scale | palette sent factor 1; fixed 305 |
| editMeshSelection | Edit Mesh Selection / Netzauswahl bearbeiten | shift+m (ws preview) | P, keys, engagement | ret | U; J evaluate-mesh-workbench (load), edit | works (read) |
| knifeMeshSelection | Knife Cut Selected Face / Ausgewählte Fläche schneiden | mod+shift+k (ws) | P, keys | ret | U | no journey |
| selectNext/Previous/Upstream/DownstreamNode | Select … Node / … Knoten auswählen | arrows (ws flow) | P, keys | ret | U (navigate-graph) | works (read); journeys use arrows on sliders and trees, not on the canvas |
| activateSelection | Open Node Ports / Knotenanschlüsse öffnen | Enter (canvas) | P, key | ret | U | works (read) |
| select all / clear | framework | mod+a, escape (fw) | keys | fw | S | works (read) |
| undo / redo | framework | mod+z, mod+shift+z | P, keys | fw | S; J undo-redo, delete-undo-redo, curved-distance, linear-pattern | works (read) |
| addGeneration | Add Generation / Generation hinzufügen | mod+shift+g (ws generations) | P, M, W | prev | S; J generate | **refused above 30 widgets** (`🛠️preview-and-flow-eval-window-command-work/🦀️.rs:25`); fixed 304 |
| removeGeneration | Remove Generation / Generation entfernen | – | P, M, W row button | prev | S | same cap (304); no arguments (305) |
| renameGeneration | Rename Generation / Generation umbenennen | – | P, M, W inline field | prev | S | same cap (304); no arguments (305) |
| updateGenerationValues | Update Generation Values / Generationswerte aktualisieren | – | P, M, W form | prev | U (`🧬️generation`); J generate | same cap (304); no arguments (305) |
| selectGeneration | Set Generation / Generation auswählen | – | P, W row | prev | S | same cap (304); no argument (305); label says "Set", id says select |
| setShowMode | Set Show Mode / Anzeigemodus festlegen | – | P, W measure | ret | S | palette sent ""; fixed 305 |
| cycleShowMode | Cycle Show Mode / Anzeigemodus wechseln | mod+alt+d | P, keys | ret | S | no journey |
| setLodMode | Set Lod Mode / LOD-Modus festlegen | – | P, W measure | ret | S | palette sent ""; fixed 305 |
| cycleLodMode | Cycle Lod Mode / LOD-Modus wechseln | mod+alt+k | P, keys | ret | S | no journey |
| toggleSun | Toggle Sun / Sonne umschalten | – | P, W measure | ret | S | works (read) |
| setSunAzimuth / Elevation / Intensity | Set Sun … / Sonnen… festlegen | – | P, W sliders | ret | S | palette set 0 / 0 / 1; fixed 305 |
| setCamera | Set Camera / Kamera festlegen | – | W orbit | ret | S | palette reset the camera; hidden by 305 |
| nodeGraphViewport | Set Viewport / Ansicht festlegen | – | W pan/zoom | ret | S | palette reset the viewport; hidden by 305 |
| setActiveExample | Set Active Example / Aktives Beispiel festlegen | – | P, N example select | prev | S, pane smoke; J examples, all-examples-1…5 | works (read) |
| importDocumentRequest | Import File… / Datei importieren… (307) | mod+o | P, M, keys, Pn | io | U; J import, import-stl-file, most solids | picker greyed out `.txt`/`.json` (`🚪️io` `model_accept_filter`, from `301`); fixed 307 |
| importDocument | Import File / Datei importieren | – | H | io | U; J as above | from `301` |
| exportDocument | Export Model / Modell exportieren | mod+shift+e | P, M, keys | io | U; J export, export-obj, export-step-file | from `300`: no progress percentage, no cancel |
| toolRunAbort and other `toolRun*` | framework | mod+. (fw) | W status | fw | J cancel-long | not read |
| flowEvalTick/Resolve/Release, flowTessellate(Cancel)Resolve, setContributions, exportShapesResolve | runtime labels | – | H | flow, io | S | not user commands |

## Viewer (`👁️viewer`)

| command | label en / de | keys | reach | route | state |
|---|---|---|---|---|---|
| setShowMode, setLodMode | as editor | – | P, W measure | view ret | palette sent ""; fixed 305 (`📜️viewer-manifest/🦀️.rs:30`) |
| setSunAzimuth / Elevation / Intensity, toggleSun | as editor | – | P, W measure | view ret | same zero values; fixed 305 |
| setCamera | Set Camera / Kamera festlegen | – | W | view ret | hidden from palette by 305 |
| setActiveExample | Set Active Example / Aktives Beispiel festlegen | – | P, N | view example | works (read) |
| exportDocument | Export Model / Modell exportieren | mod+shift+e | P, key | view io | from `300` |

No viewer journey was found beyond the `examples` journey's surface switch. The viewer has no cycle chords (editor has mod+alt+d / mod+alt+k).

## Against the generation2d editor

| topic | 2D | 3D before | 3D after 304–307 |
|---|---|---|---|
| id/value commands in the palette | arguments declared, held by `🧫️command-arguments` | 13 editor + 5 viewer commands without | same law in 3D |
| graph authoring rows, clipboard | yes | refused / absent | yes |
| large paste from the clipboard | stepped, progress and cancel | – | **one step** |
| large paste row from the node graph | 8 MiB wire, stepped | – | refused above 8192 B (`🖼️play-app…/🦀️.rs:113`) |
| generations on large graphs | unlimited | 30 widgets | unlimited |
| transforms, mesh edits, graph keyboard navigation, camera, sun, LOD | not offered | yes | yes |
| `connectMediaPorts`, `moveMediaNode`, canvas pointer verbs | yes | covered by graph rows / not needed | same |
| file import | SVG/DXF drawing | 3D files (`301`) | 3D files and documents |
| export | SVG, PDF, PNG, DXF | mesh formats, STEP, GLB | same |

## Still open

1. **Stepped paste for 3D.** Needs an own `nodeGraphEdit` factory with the paged wire bound (2D: `🧵️retained-commands/🦀️.rs:177`, `:637`) plus its proofs, tool id lists and count laws. Then port `PasteBuild`.
2. **Duplicated authoring code.** 306 copies 2D's `🧩️authoring` (about 700 lines) and `📋️clipboard` with 3D leaves. The clean form is one crate in `🌀️procedural/🫀️foundation` over a leaf-builder trait (`difference` is the only mutation-typed function: create, delete, delete position, update/replace, move, connect, disconnect). It changes 2D files and foundation, outside this area.
3. **Reset of a typed operator input** is refused in both editors.
4. **No "frame graph" command** (the shell expects an app action `zoomToFlow`; neither manifest declares one).
5. **Raw id fields** in the palette for widget, generation and question ids: no picker.
6. **Export** has no percentage and no cancel (`300.md`).
7. **No journey** for graph authoring, clipboard, palette argument forms, knife cut, reorganize, show/LOD cycling, camera, sun, or generation remove/rename. I added none: they need a serve instance to be written against real targets.
8. No fault found in shared framework code, so no framework diff is proposed.

## Follow-ups when 304–307 are applied

- Lock refresh: `semio-s-artifact-procedural-3d-node-graph-edit` gains `semio-framework-diagnostic` and `…-3d-mut-synapses`.
- Regenerate app descriptors if their tests ask (argument lists, palette flags, import labels).
- Run: `✏️editor` laws (`every_command_declares_the_arguments_it_takes`, `a_generation_gesture_answers_the_same_extent_whatever_the_graph_holds`, `authoring_rows_edit_and_undo_as_the_fixture_says`, `group_and_dissolve_return_the_grouped_operators`, `copy_cut_and_paste_edit_and_undo_as_the_fixture_says`), the `🗿️artifact-surface` accept-filter law, and the new `bun` tests.
- Unchecked: whether the `Notify` effect of an adjusted graph edit is admitted on a route that declares only the artifact lane (2D's route is declared the same way).
- Line numbers above are the live tree's.

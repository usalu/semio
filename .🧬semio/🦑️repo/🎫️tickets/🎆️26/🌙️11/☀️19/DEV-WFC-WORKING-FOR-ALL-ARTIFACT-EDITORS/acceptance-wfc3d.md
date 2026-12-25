# 🧊️ Wfc3d acceptance in the browser (static trial site, release core, 1440 × 900, 2026-12-24/25)

The site runs the core from before the fixes marked "fixed": **not compiled, not run**, to be confirmed with the next core link.

| # | Path | Result | Observation |
|---|---|---|---|
| 1 | Start | works | about 15–20 s; "Tower With A Cantilever", two windows |
| 2 | Tower orientation | faulty, fixed | lies on its side. Inspector: storey-0 position 0,0,0 size 2 × 3 × 2, storeys step along y; the scene is z-up (camera up z, "Elevation (Z)"). The example data was y-up (facade strip too). Both examples now stand along z, and the graph plan draws height upwards (y - z) |
| 3 | Graph window | faulty (shell) | empty below the status line; console "Canvas attachment failed Error: recursive use of an object detected which would lead to unsafe aliasing in rust" at `GraphSession.attachCanvas` |
| 4 | Select in the preview | works | inspector "Slot storey-0", tree row marked, label in the preview |
| 5 | Select in the tree, Shift+click range | works | 3 slots selected, inspector shows shared values |
| 6 | Cmd+click to add | not proven | the added modifier replaced the selection; may be the test tool |
| 7 | Escape | faulty | after Escape the inspector still showed "3 slots" (focus was in the tree panel) |
| 8 | Inspector: state, candidates, neighbours, geometry | works | |
| 9 | Solve (Actions menu) | works, with an error | "Finished · Collapsed: 4 · Pinned: 1"; console "[os-shell] program tool notification failed Error: tool-notification.window-unresolved" (shell) |
| 10 | Actions menu label | faulty, fixed | "Export……": the command label carried an ellipsis and the shell adds one |
| 11 | German | works | menu, panels, window titles and run panel switch; run counters read "Listenteil/Listenteile" |
| 12 | Import of a 8 × 8 × 6 problem (384 slots, 104 KB, fed inside the page) | faulty, fixed | "Der Vorgang wurde abgelehnt [plugin.command-wire-exceeds-maximum]: command wire exceeds its declared maximum: 104456 bytes over 65536". The editor declared no own bound, so files above 64 KiB (it offers 256 KiB) and results of large documents (`commit-fill`) were refused |
| 13 | Import of 6 × 6 × 4 (144 slots, 38 KB, fed inside the page), reload | works | preview draws all open slots; the document survives the reload after the crash of row 12; language stays |
| 14 | Start from "Tool runs", live preview, pause | works | decided count and candidate marks update live; pause after 12 of 144 |
| 15 | Graph window during a run | faulty, fixed | status line stayed at "Löst · Kollabiert: 1 · zuletzt: s0001" while paused at 12: the run declared only the preview, so ticks never repainted the graph |
| 16 | One step (twice) during a pause | works | exactly one decided slot per press (12 → 13 → 14 of 144) |
| 17 | Resume, cancel | works | cancel: "Abgebrochen, nichts wurde geändert", views back to unsolved |
| 18 | Solve 144 slots | works | about 7 s, preview and counts live |
| 19 | Keep (Shift+K), undo (Cmd+Z), redo | works | 144 pins in one step, one undo removes all, redo restores |
| 20 | After Keep of everything | works | inspector "Entschiedene Slots 144 / 144" |
| 21 | All slots pinned, then Start | works | "Fertig · Kollabiert: 0 · Angeheftet: 144" |
| 22 | Undo and redo of an import | works | one step each |
| 23 | Tool runs after the document changed | faulty (shell) | the panel keeps the finished run of the earlier document ("Festgelegt: 144/144" on 5 slots) |
| 24 | Collapse selected (Shift+Enter) during a pause | works | the 8 shown slots kept, the selected one added (9), the rest open |
| 25 | Keep offered with nothing solved | faulty, fixed | the summary and the slot actions offered "Gezeigte Kacheln behalten" before any solve |
| 26 | Inspector right after opening, 144 slots | works, slow | section headings without rows for about 4 s |
| 27 | Turn the view, then solve | works | the pose reaches the program (`data-camera-json` equals the viewport) and stays over the whole run |
| 28 | Reload with the 144-slot document and its history | faulty (shell) | the saved document does not open: "document archive parent hydration stood still for 30 s in DecodeForward while its turns spent fuel" (`plugin.document-load.failed`); the folder is detached and a fresh document shows |
| 29 | Speed of a run, 144 slots | faulty, fixed | 6.9 s (`performance.now()` around Start to "Fertig"), first progress after 0.5 s, 42 distinct counts seen, 156 frames, longest frame 625 ms: one tick per decision, about 48 ms each, while the engine needs milliseconds. A tick now carries max(slots / 24, 1) decisions: 24 to 47 ticks, expected 1.2 to 2 s |
| 30 | Contradiction (two pinned slots whose tile may not neighbour), then Start | works, cause missing, fixed | "Contradiction at slot s0001", cross and "✕ 0", graph node "No candidate is left". New "Cause" row naming the pins |
| 31 | Pinned slot in a contradiction | faulty, fixed | labelled "s0000 · 3" (three candidates); it now counts one |
| 32 | "Change solver…" row of the artifact tree | faulty, fixed | "A required argument is missing."; the row is gone, the command panel has the form |
| 33 | Light appearance, English | works | both switch live; editor texts follow |
| 34 | Release (Shift+U) and pin (Shift+P) on a slot chosen in the tree | not proven | no change seen; the keyboard focus was still in the command panel's language list |

Not tried or not testable: export (a download needs the user's permission), change of the seed while a solve runs (covered by a mounted case), pin and restrict through the inspector buttons, Finalize, large documents above 144 slots (row 12), grid2d's "SurfaceReconcileUsage" (not reached: the largest document drawn had 144 slots).

"Collapse selected" from the other window: works here (row 24). Raw ids: slots, edges and rules are named by id in tree and inspector (tiles by label); rules could use tile labels as grid2d now does (open).

## Speed (row 29)

6.9 s for 144 slots was one tick, one full repaint and several host turns per decision (about 48 ms each); the engine needs milliseconds for this problem. Ticks now carry `max(slots / 24, 1)` decisions (`VISIBLE_TICKS`), so a run shows 24 to 47 steps (fewer only below 24 slots, one per decision) and should end in 1.2 to 2 s; `completed` still counts decisions, a step during a pause stops at one. The first step after a pause delivers the tick that was in flight. The graph now repaints with every tick too (row 15), which is included in that estimate only if its repaint stays as cheap as the preview's; not measured.

## Shell and site (exact wording)

1. "Canvas attachment failed Error: recursive use of an object detected which would lead to unsafe aliasing in rust" (node graph engine, graph window stays empty).
2. "[os-shell] program tool notification failed Error: tool-notification.window-unresolved": a `setActiveTool` effect of a menu-bar dispatch has no window (`🏛️ShellHost/⚡️host-effects`, `windowId = baseSession.viewState.windowId ?? resolved.windowId`).
3. The refusal above is shown with its English detail text in the German interface.
4. After the refusal of row 12 the next command killed the program: "original-turn.native-return-refused: semantic: InvariantViolated: typed producer changed its original action storage or factory", "guest of actor wfc#1 is dead"; only a reload helps.
5. Selecting in the empty graph window: "RuntimeError: unreachable" from `GraphSession::selection_union_bounds_screen_json` (`panic_already_mutably_borrowed`).
6. "[os-shell] a folder read-back could not be restored ... plugin.document-load.failed ... document archive parent hydration stood still for 30 s in DecodeForward" after a reload (row 28).
7. "RuntimeError: unreachable" also from `GraphSession::selected_node_ids_json` (`panic_already_mutably_borrowed`).

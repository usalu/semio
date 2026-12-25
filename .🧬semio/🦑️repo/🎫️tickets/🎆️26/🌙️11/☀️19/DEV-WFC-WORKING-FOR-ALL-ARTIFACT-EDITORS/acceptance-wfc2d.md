# wfc2d browser acceptance

Static trial site `http://127.0.0.1:8788/wfc2d/`, release core, built-in browser, 1440 × 900, 2026-12-25. Documents: Terrain Ring (6 slots) and an imported 144-slot grid (264 edges, 3 tiles, 5 rules).

| # | Path | Result | Observation |
|---|------|--------|-------------|
| 1 | Start, load | works | |
| 2 | Click, Shift, Cmd, rectangle, Escape on the preview | works | |
| 3 | Zoomed preview: rectangle and plain click | works | the right slots, at once |
| 4 | Inspector of a slot: state, candidates, entropy, neighbours, tiles, geometry | works | tile rows are blank for a moment after expanding |
| 5 | Solve with live frames | works | 144 slots: about 47 decided after 2 s, 97 after 6 s |
| 6 | Pause, step, abort | works | abort: "Aborted, nothing was changed" |
| 7 | Collapse selected during a pause | works | keeps the decided slots and adds the selected one (21/144) |
| 8 | Seed change after a solve was started | works | the run shows "Solved" 144/144 with seed 5 |
| 9 | Keep, Release, Exclude, undo, redo, collapse selected | works | Keep pins the selected slot only |
| 10 | Contradiction | works | red cross, "Contradiction: no tile fits", cause in the neighbour rows ("supports 0/3") |
| 11 | Resize a slot in the inspector, undo | works | |
| 12 | Edge selection from the tree, Disconnect, undo | works | tree, preview and inspector agree |
| 13 | Tile weight edit in the inspector | works | |
| 14 | Import Board, 144 slots | works | all slots drawn |
| 15 | Export Board | works | SVG, PNG, PDF, DXF, DWG, JSON and text offered; SVG run with the download held in the page, honest notice about unsolved slots |
| 16 | English and German | works | example tile labels and relation names are document data and stay English |
| 17 | Light and dark | works except the graph window | the empty graph window stays light |
| 18 | Reload with a small document | works | |
| 19 | Reload with the 144-slot document and its history | **fails** | "The saved document could not be opened"; same result with "Reopen last document" |

## Editor faults, fixed in the sources (not compiled)

- A finished partial run left the activity marks (`👀️collapse-view`, fixture case "finished run"; TypeScript oracle: 2 pass).
- "Keep" was offered with nothing solved (`📌️panels/🔍️inspection`, live-run `keep_is_offered_only_for_a_shown_result`).
- The candidate badge overlapped the slot name (preview window).
- The tiles header was truncated; the legend is now one "Standing" fact per tile.
- The tree named rules by tile ids and started a description without a relation with "·" (`📌️panels/🗿️artifact`, live-run `the_tree_names_a_rule_by_its_tile_labels`).
- A solve of one part showed "List part: 1 / List parts: 1" (fill tool, assertion in `one_semantic_step_publishes_one_visible_turn`).

## Editor faults, open

- Decided slots on a dense board show the tail of the layer name `slot·tile` beside the tile image ("ass"). The name is also how the tests read the decisions.
- A contradiction's state reads with two signs ("∅ … · ⚠").

## Graph window: unreadable on opening (reported by the coordinator, fixed in the sources)

With the corrected engine the graph opens at zoom 0.30: nodes of 40 × 14 screen pixels spread over about 1700 units, no names. The graph engine sizes every node itself (72 to 220 wide, 58 tall) and draws names from about zoom 0.65, so the editor only places them. The scale is now `wfc2d_graph_scale(document)`: the median over the slots of what each needs so that its node clears its tightest neighbour (two-room corridor and facade strip 140, both hex rings 46.7). Captions are cut to 20 characters, which the widest node draws whole. All four examples fit a 700 × 800 window at zoom 0.83 or more; the 144-slot board stays an overview until one zooms in. Tests: `every_example_opens_as_a_readable_graph` (not compiled) and its d3-array oracle `🧪️tests/🔭️graph-scale` (1 pass), same fixture. The scale follows the positions, so a drag that changes the median rescales the graph. Not seen in a browser.

## Not tried

Resume and Finalize in the middle of a run, move a slot, connect, pin and restrict through the tile rows, Keep of everything, export formats other than SVG, the graph window paths (window empty).

## Shell and site (exact wording)

- Reload, severe: "The saved document could not be opened. It stays unchanged; download it or start a new document. What you see now is not saved." Console: `plugin.document-load.failed` "document archive parent hydration stood still for 30 s in DecodeForward while its turns spent fuel: hydration[phase=DecodeForward record=4 operation=0 edit=4 fold_completed=65 progress=PersistedDocumentHydrationProgress { completed: 69, total: 80 } active=false fold_job=none mutation=Some((false, false, false)) constructing=false output=false diagnostic=None last_wait=[]]", origin "framework". Until then the window shows the default example.
- Also shown once: "The folder was detached because its document was not loaded; nothing is saved to it. Reconnect the folder to load its document."
- Graph window empty. Console: "Canvas attachment failed Error: recursive use of an object detected which would lead to unsafe aliasing in rust"; `Uncaught RuntimeError: unreachable … cell::panic_already_mutably_borrowed … GraphSession::selection_union_bounds_screen_json`.
- `[os-shell] program tool notification failed Error: tool-notification.window-unresolved`.
- A refused Import Board says nothing, and afterwards Import Board opens no file dialog until the page is reloaded.
- A run that ends in a contradiction is headed "Finalized · Complete (10/10)".
- German: the command tabs "Open", "Artifact", "Save", "Document", "History", "Transfer" stay English.
- The inspector's "Solve" did not start a run once, right after closing the Command panel; "Start" in Tool runs did. Not reproduced.

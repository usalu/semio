# Verb scope decisions: one id, one scope

Rule (product owner): an ACTION affects just the current window (camera, or modifying the artifact with the help of ONE window: canvas, graph or text gestures that carry window data). A COMMAND affects the complete artifact (explicit arguments, no window data). Nothing below was compiled or run; every edit is unverified until the coordinator's build.

Method: every handler and caller of each id was read (args record, `cfg`/window use, phase/transient/window-id use, publication lane, callers in menus, panels, drops). The scope was decided per verb and applied to every app. A remaining difference is an exception with its reason.

## Decision table

| id | scope | what changed | per-app exceptions (reason) |
|---|---|---|---|
| addFrame | command | layout moved action -> command (fem3d already command). New explicit arg `pageId` on `AddFrame` (optional; absent = first page, no window config read). Window callers carry the window data: catalogue row and context menu pass the active page id, `canvasDrop` passes it into `add_frame::handle`. | The two ids share a name but not a meaning (layout: box on a page; fem3d: structural beam member); scope is now identical (command). |
| addNode | command | dag action -> command. | none. The dag handler reads only `{kind, x, y}` args (default spot when absent). |
| addStep | command | sequence, process3d action -> command (forms, playbook, imperative already). | none. Handlers read only args (`kind,x,y` / `measure`), no window data. Drops stay actions (`addStepDropped`, `dropStep`). |
| moveStep | command | sequence action -> command (others already). | none. Absolute `{nodeId,x,y}` args. Drag gestures stay `nodeGraphEdit`. |
| connectMediaPorts | command | flow action -> command (generation2d, dag already). | flow builds its scratch host from the main-window config only to seed catalogue and canvas options; endpoints are explicit args, the result does not read them. |
| reorganize | command | flow and sequence action -> command (others already). Sequence: `Reorganize { orientation: Option<String> }`, default `leftRight` (`DEFAULT_ORIENTATION`, independent of any window); the retained persistent job reads the payload, not the window config. The window passes its own orientation: the context menu item carries `orientation` from the main window config (`sequence_context_menu_items` takes it), so window behaviour is unchanged. Declared arg `orientation` (select). | none. flow builds its scratch host from the main-window config only to seed catalogue and canvas options; the layout does not read them. |
| nodeGraphEdit | action | architect, mathematical, wfc3d command -> action (flow, sequence, generation2d/3d, trinity rewriting, dag already actions). | none. It is the node-graph canvas gesture batch (rows, drag transaction, window surface id). |
| textEdit | action | vcs command -> action (writer, jack, stdio window kit already actions). | none. The handler is a typing delivery with the window typing buffer (`TYPING_BUFFER_ARG`, idle commit), proven by the vcs typing-run law that dispatches it with a window view state. |
| translateSelection, rotateSelection, scaleSelection | split | shooting action -> command. | ACTION (each declaring function carries an emoji docstring saying so) where the id is also the streamed gumball gesture (`phase` stream/commit/abort, `window_id`, window gesture slot or window transient): generation3d, fem2d, fem3d, layout, puzzle2d (puzzle2d moved command -> action, nudges carry `phase` and use the window gesture slot and window proximity radius). COMMAND where the verb is a one-shot numeric pose delta on explicit ids or the shared selection: shooting, lowpoly, cad, puzzle3d, puzzle5d. |
| deleteSelection | command | none. | Draw applied it on 29 Nov 13:17: command, same handler, no `deleteNodes`. Compiles (`check --tests` over 11 Draw crates); its laws have not run yet. |
| setGridSpacing, setGridVisible | action | none. | note stays COMMAND: it publishes on the Artifact lane (grid is document data). Every other app publishes on WindowConfig. |
| setSunAzimuth, setSunElevation, setSunIntensity, toggleSun | action | none. | shooting stays COMMAND: verified artifact data (`ChangeSceneSun*` mutations, Artifact lane, `scene.sun` in the document). Others are viewport lighting on Config/WindowConfig lanes (generation3d, process3d, lowpoly, cad, puzzle3d, puzzle5d). |

## Files changed

- vcs: `🧭️editor-and-manifest/🦀️.rs` (textEdit action).
- mathematical: `🎛️play-app-editor-and-constructor/🦀️.rs` (nodeGraphEdit `.mutation`, `.action_args`).
- architect: `🏛️program/.../✏️editor/🦀️.rs` (nodeGraphEdit `.mutation`).
- wfc 3d: `🧊️3d/.../✏️editor/🦀️.rs` (nodeGraphEdit `ActionDefinition`).
- flow: `🚀️app-assembly/🦀️.rs` (connectMediaPorts, reorganize commands, `.command_args`), `🧪️tests/⚖️declared-verbs/🦀️.rs` (law text and command list).
- sequence: `🎹️app/🦀️.rs` (addStep, moveStep, reorganize commands with `orientation` arg, context menu passes the window orientation, window ref removed), `🎮️commands/🔄️layout/🦀️.rs` (payload field, default), `🔁️persistent/🦀️.rs` (job reads payload), tests (`Reorganize { orientation }`, topBottom test passes it explicitly, context menu law call).
- Docstrings on the gumball ACTION declarations: fem2d, fem3d, layout, puzzle2d, generation3d manifest functions.
- process: `process3d/.../✏️editor/🦀️.rs` (addStep `.mutation_command`, `.command_args`).
- dag: `🦀️.rs` (addNode command, `.command_args`), `🧪️tests/🔬️unit/🦀️.rs` (`every_declared_action_is_registered`).
- layout: `🎮️commands/🖼️add-frame/🦀️.rs` (`page_id`, no window read), `🎮️commands/📥️canvas-drop/🦀️.rs`, `🧱️create-layout-app/🦀️.rs` (command, `pageId` arg, ref removed), `📌️panels/🛍️catalogue/🦀️.rs` (`render` and `catalogue_tree_item` take the page id), `🕹️layout-play-app/🦀️.rs`, `📋️ui-values-and-context-menus/🦀️.rs` (`layout_context_menu_items` and `layout_add_frame_items` take the active page id), tests `🧪️tests/🔬️unit/🧪️cases.rs`, `🎮️commands/🖼️add-frame/🧪️tests/🔬️unit/🦀️.rs`, `📌️panels/🛍️catalogue/🧪️tests/🔬️unit/🦀️.rs`.
- shooting: `📋️manifest/🦀️.rs` (translate, rotate, scale `.mutation_command`).
- puzzle 2d: `🚀️app-assembly/🦀️.rs` (translate, rotate, scale back to `.action_with` with category `transform` and `.action_args`).
- Program matrix `🧮️program-matrix.json`: `commandVerbs` gained `dag.addNode`, `process.addStep`, `sequence.addStep`; lost `mathematical.nodeGraphEdit` (now an action pinned in `pluginVerbs`).

## Other id pairs (scan of all plugins, Rust declarations; TS plugin code declares nothing)

TS plugin files contain no action or command declarations (all manifests are Rust, TS only reads the derived descriptors), so the TS scan covered tests, journeys and fixtures: nothing dispatches the moved ids with a scope-specific address (funnel resolves both). The scan found no other id with two scopes. Heuristic false positives checked by hand: bim (table-driven declarations, all commands), flow generation verbs (mode commands), sourcing `loadDocumentJson` (a `CommandDefinition`), puzzle `focusSelection`/`setFillCount` (actions everywhere).

## Not verified / follow-up

- Nothing compiled or run. Risk points: the layout signature changes (`layout_context_menu_items`, catalogue `render`), the new `AddFrame.page_id` record field (text/binary round trip law), puzzle2d and shooting declaration laws, flow declared-verb law (28 verbs, agent-lane divergences `evaluate`, `focusSelection` could change now that `connectMediaPorts` and `reorganize` are probed as commands).
- Generated hub component descriptors (`🧩️component/🔣️.json` and `🛂️.descriptor.semio`) still list the old scopes for vcs, mathematical, architect, wfc3d, flow, sequence, process, dag, layout, shooting, puzzle2d: regenerate with `repo run semio-hub-<name>-component:component`, never by hand.
- Open follow-ups: layout `addPage` and `patchPage/patchFrame` still default to the window active page when `pageId` is absent (they stay actions).

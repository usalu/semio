# 🕸️ Flow canvas editing commands

No Rust was built. Every Rust change below is checked by reading only.

## Done, by code path

- **Rows** `nodeGraphEdit`: `paste{text,x,y}`, `duplicate{nodeIds}`, `makeCluster{nodeIds,name}`, `dissolveCluster{nodeId}`, `renameCluster{nodeId,name}`, `setNodeParam{nodeId,key,value}` (`null` resets), `insertWired{neuronKind,x,y,nodeId,portId,direction,newPortId}`, `reconnect{synapseId,sourceNodeId,sourcePortId,targetNodeId,targetPortId}`. Type `NodeGraphAuthoringRow`, schema `🔣️node-graph-edit-rows`, corpus `🧫️node-graph-authoring-rows`. Other apps refuse them by name.
- **Flow command**: all eight run as `FlowNodeGraphEditOp`, one edit (one undo step) per command. `makeCluster` keeps selected output nodes outside and feeds them from cluster outputs; it refuses cluster nodes.
- **Edit rules** (`📐️edit-rules`): induced-subgraph copy, clipboard text, free ids and placement, node values, reconnect. Corpus `🧫️graph-authoring`.
- **Clipboard**: `FlowPlayApp` implements copy, cut, paste (between documents too, the text is the fragment). Framework fix: the clipboard lane now passes the composed children to the editor, and cut publishes child preparations.
- **Host**: unique cluster ids; dissolving removes generated boundary variables and rewires; slider min/max/step survive the bridge.
- **Keys**: Ctrl/Cmd+D duplicate (any number), Ctrl/Cmd+G group, +Shift ungroup, F2 rename cluster (EN/DE label).
- **Context menu**: duplicate selection, group into cluster, dissolve cluster (EN/DE).
- **Slider**: the DOM number button is gone; Enter still opens exact entry. The engine draws the value.
- **Side palette**: operator names in the interface language and an "Extension problems" section.
- **Retirement**: `action_args` and `notice` of `NaturalFileImportJob` retired; corpus updated.

- **Open cluster** (`🗂️cluster-level`): Enter or double-click opens a subgraph scene with breadcrumb, Escape goes back, camera kept per level, boundary inputs and outputs shown.
- **In-place editors** (`🎛️operator-inputs`): toggle, choice, color, date, button, number, text and file on unwired input rows, through `setNodeParam`; keyboard reachable, EN/DE, 4 MiB file limit.
- **Wire dropped on nothing** (`🪢️wire-drop`): flow wasm verb `takeWireDropJson` (2611), search narrowed to fitting operators at the release point, `insertWired` adds and wires in one edit. Reconnection needs nothing from the browser: the engine's journal rows pass through.
- **Side palette**: rows read `inputs → outputs` by the extension's channel names; a section takes its operators' shared group name.
- **Outline**: buttons Open, Duplicate, Rename, Ungroup per node and Group for a selection (EN/DE).

## Not done

- Inside a cluster: context menu and clipboard shortcuts are not wired (selection stays local to the level); duplicate, group, ungroup and rename work from the outline.
- Cluster layouts live in the top cluster's `flow.nodes` (`inner/node` for nested ones). Inner edits are overlay params on the top cluster node (`~node|id`, `~field|id|key`, `~at|id`, `~wire|node|port`, `::` for deeper), so different fields merge and one field resolves like any node param; the founding `tree` is not rewritten. Ids of nodes added inside a cluster carry a hash of the command identity (`replica_unique_ids`); a repeated input/output channel name is numbered on assembly; `preview` is kept in the cluster's chrome. Top-level ids are still the next free name.
- Inner values are a zero-dispatch read of the session cache (16 items, depth 8). A fold and a repeat show their first round; a node the cache does not hold shows nothing.
- The search after a wire drop offers operators only, not sliders, notes or other widgets.
- None of this was tried in a running app (needs the wasm build).

## Full editor inside a cluster (round 3)

- Envelope field `path` (1–32 cluster ids, schema + `node_graph_edit_path`) and row `insert` (`kind`, `neuronKind`, `x`, `y`; `clusterInput`/`clusterOutput` add ports). One command = one child edit = one undo step; `level_entries` writes overlay params (`cluster_overlay_entries`), applied by `apply_cluster_overlay` in `widget_from_node` and the composed-source assembly.
- Refused: a cluster inside itself (EN/DE), wiring into an input or out of an output, output nodes inside, grouping ports. Copies drop ports.
- Wires to removed ports stay and show as `name ?` (`cluster_io_layout`).
- Paste, duplicate and dissolve settle by real footprints (`FlowHost::settle_widgets`); the fixed 96×60 footprint is gone.
- Values: `🪆️cluster-levels` adds rows `cluster[#item]/node` to the scene eval JSON; the level shows them with an item stepper.
- Cases: `✏️node-graph-edit/🧪️tests/🧫️fixtures/🧫️cluster-level` (TS oracle `🧪️cluster-level`).

Round 3 additionally for the combined run (not built yet): Rust `rows_with_a_path_edit_the_cluster_body_one_undo_step_each`, `duplicated_nodes_never_overlap`, `a_cluster_publishes_the_values_of_its_inner_nodes`, `a_paste_lays_new_nodes_and_wires_down_under_free_ids`, the node-graph authoring row decoder law; crates tool-machine, os-flow artifact + host session, flow edit-rules/inferences/editor-leaves/editor.
TS round 3: cluster level 6 + hook 2, cluster-level oracle 1, row ownership 4, edit-rules oracle 4, outline 3; `bun build --no-bundle` of NodeGraph host and path bar OK.

Cluster replicas: `✏️node-graph-edit/🧪️tests/🧫️fixtures/🧫️cluster-replicas`, TS oracle 1 pass, Rust `concurrent_inner_edits_of_one_cluster_both_stay` (not built). Crate flow schema joins the run.

Rust `two_replicas_adding_at_once_add_two_nodes` (not built).

Not done: context menu and clipboard inside a level (keys that need a selection act on the focused node only); paged, cancellable values for every item and every fold/repeat round.

## For the combined run

Crates: `semio-framework-tool-machine`, `semio-os-flow` and its host, flow `editor-leaves`, `inferences`, `viewer`, `editor`, the plugin declaration crate, and the node-graph-edit consumers (sequence, wfc 2d/3d, dag, generation2d/3d, trinity rewriting, mathematical equation, hub space).

Rust tests: `the_authoring_rows_decode_or_refuse`; the four new tests in `📐️edit-rules/🧪️tests/🔬️unit`; host `collapse_then_explode_round_trips`; command laws `a_wire_dropped_on_nothing_inserts_one_wired_operator_as_one_edit`, `grouping_leaves_output_nodes_outside_and_feeds_them_from_the_cluster`; `palette_rows_and_sections_read_the_extension_texts`; flow wasm `schema_and_fixtures_publish_every_operation_and_fixed_law`, `every_schema_feature_has_a_distinct_action_binding`. The flow wasm package must be rebuilt for `takeWireDropJson`.

## TypeScript results

Pass: row ownership (3), flow command retirement (1), edit-rules oracle (4), keymap (30), flow keys (11), cluster level (6 + hook 1), operator inputs (19), wire drop (8), outline (3), canvas local select (8), flow wasm schema oracle (110 operations).

Test files: `♿️outline`, `🗂️cluster-level` (two), `🎛️operator-inputs`, `🪢️wire-drop`, `⌨️flow-keys`, `⌨️keymap` under NodeGraph; `🧶️node-graph-hosts` waits for the wasm (`hitLayersAt` is exported again, nothing left to fix there for it).

## (a) Replica-unique top-level ids — done

`replica_id(seed, id)` / `ContentEdit::replica_unique` in `📐️edit-rules` rename every node and wire a gesture adds (insert, paste, duplicate, group, ungroup, add widget, connect). Case `🧫️replica-ids` (two replicas) with a node:crypto oracle; `🧫️cluster-replicas` gained the same channel name added by two replicas (numbered input1, input1_2).

## (b) Editor functions inside a level — done, Rust not built

- Selection ids in a level are `cluster::node` (nested `a::b::node`). The browser level scene keeps the interaction domain with the path in its target prefixes and receives only its own part of the selection (`levelSelection`); the guest splits with `flow_level_selection`.
- Guest: `interaction_topology` registers inner nodes and wires; `interaction_select_all` stays in the selected level; copy, cut, delete (both routes) and paste go through `level_edit_emit` / `level_body`. Paste lands in the level the window shows. A copy never carries cluster inputs or outputs, so it pastes into any level or document.
- Context menu inside a level (same row builders as at the top): add node, reorganize, select all, duplicate, replace image, group, ungroup, run mode, focus selection, clear selection, preview on/off, delete. The browser does the level parts: canvas search inserts into the level, reorganize lays out the level's own nodes and sends one edit, focus selection moves the level camera, preview ids are stored as `cluster::node`. Replace image now opens a file picker in the browser at every level (before, nothing handled the action). The picker and the level reorganize have no automated test.
- `levelAction` now forwards every action except the camera; `addWidget` and `patchFlowWidgets` are turned into level edit rows.

## (c) Values for every item and round — done, Rust not built

- New command `setClusterView` (`FlowCommand` row) stores `{path, picks:[{item, round}], count?}` in the main window config field `clusterViewJson`; `count` (at most 64) asks for a range of items or rounds from the last pick on.
- `⏱️eval-session/🪆️cluster-levels`: `request_cluster_level` registers the request (from the arm probe), `advance_cluster_level` walks at most 4 body runs per `flowEvalTick` (job phase 15) against the cache and keeps the cursor on the session. A render only reads published rows. `flowEvalCancel` stops it; a new request resumes. It starts over when the cluster or its input changes.
- Rows: `cluster/inner/node` (focused instance), `cluster/inner/#index/node` (each instance of a range), `cluster/inner/@` = `{item, items, round, rounds, more, ready, done, total, loading, halted}`.
- Browser: item and round steppers, "Loading values" with a progress bar and Cancel (`flowEvalCancel`), `levelInstances` reads a range. No list view uses the range yet.

## Also

- `♻️retirement` fixture: added the rows `FlowEvalCancel` (run-control's command, was missing) and `SetClusterView`.
- `🔬️source-contract`: the host-wire cases must be exactly the tool ids of `FLOW_EVALUATION_TOOL_IDS` and `FLOW_HOST_ONLY_TOOL_IDS` (read from source); the whole suite passes.
- TypeScript passes: source contract, replica-ids, edit-rules oracle, cluster level (12 + hook 2), NodeGraph tests except `keyboard-connection` and `hover/async-pointer` (vitest-only mock helpers under bun).
- Open: the command-retirement fixture test misses the row `FlowTessellateResolve`, added by another agent while this was written.
- Crates to build: flow host (`semio-os-flow`, host session), flow `schema`, `editor-leaves`, `mutations`, `inferences`, `editor` (+ `retained`), window `config`, `viewer`, artifact root; test crates of each. New Rust tests: `two_replicas_gesturing_at_once_mint_different_ids`, `a_repeating_cluster_publishes_the_round_asked_for`.

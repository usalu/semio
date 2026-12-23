# 🖼️ Canvas engine (sections 1–4, 7, engine part of 8 of `flow-canvas-design.md`)

State: code written, **nothing compiled and no Rust test run**. No test count, no benchmark numbers, no pictures exist.

## Why nothing ran

The baseline probe, the DAG model test run and nothing else were started; both only queued (capacity ledger, then compiler lane pool: host volume has no room for another lane image) and were stopped. The build queue rule then forbade further builds. No "before" benchmark numbers exist, and none can be taken any more without a second copy of the old tree.

## Built

- Shared glyph-advance table (`canvas/scene/text/glyph-advances`), schema, 45-case fixture, ttf-parser oracle test; `label_extent` and `advance` use it.
- Tokens: rows 18, header 22, footer 18, padding 8, icon 16, width 72–220, placement gap 16, level floors 0.40/0.60/0.80/1.50/2.75, fade 0.05, category hues/luminance, text 14 px clamped 11–20, secondary 0.85. Zoom shift removed. Generated Rust/TS/CSS/Python tokens regenerated with `repo run @semio-tech/ui-styling-tokens:generate`.
- One footprint, one row layout for all six levels (`node-rows`, contract `semio.dag.node-rows/v1`), typed `DagNodeFacts`, spatial index, row cache, culled painting, counted work (`DagFrameWork`), clamped camera, free placement and drop offset, non-overlapping column layout, linear cycle check on rebuild, unresolved ports, `extension missing` / `Erweiterung fehlt`, reduced-motion flag.
- wgpu shell draws the published rows without refitting.

## Tests written, none run

`board_dag_model_layout_check` (overlap, containment, 11–20 px, per-level promises, footprint, text size, cross-fade, contract fields, category contrast, missing-extension words), `board_dag_model_pictures` (SVG sheets, env `SEMIO_CANVAS_PICTURES`, `SEMIO_CANVAS_PICTURE_FONT`), `board_dag_host_visible_work` (counted work, drop, placement, layout), `board_dag_host_frame_speed` (env `SEMIO_CANVAS_BENCH_REPORT`), `canvas_scene_glyph_advances`; existing DAG model, DAG host and board schema tests adapted to the new behaviour. The layout check was never seen to fail.

`repo bench` was not used: `repo bench run` works on a disposable copy of the tree, so the numbers come from the env-gated probe test.

## Crates to run

`semio-os-infinite-board-dag-model`, `-dag-graph`, `-dag-host` (each with `testkit`), `semio-os-infinite-board-schema`, `semio-os-infinite-directed-presentation`, `semio-framework-canvas`, `semio-framework-canvas-scene`, `semio-ui-styling`, and the users `semio_os_flow` host, the infinite board facade and the wgpu renderer target.

## Hosts must

- **Flow host:** fill `DagNodeFacts` per node (title, full and short title, category, summary, error, control, port name/full name/short/value/item count/type/cardinality/default, cluster picture) with `set_all_node_facts` (once per snapshot) or `set_node_facts`; `dag_extension_missing_error(locale, id)` for `$extension` nodes whose operator is missing; set `viewport.reduced_motion`; call `graph.free_position` on insert, paste and grow.
- **Browser (NodeGraph):** consume the new rows (`canvas-contract.md`); `layout`, `kind`, `nodeW`, `nodeH`, `maxScreenW`, `maxScreenH`, `fontScreenPx` are gone.
- **Other graph users:** node sizes now follow content; `computation_name_world_center` returns the header centre; `note_text_origin_x` takes `(node, text, font_px)`; `label_extent` widths come from the table.

## Not done

- Floating controls: no reveal-camera API (design §4, "view moves").
- Automatic layout of a selection only (whole graph spreads columns).
- Cluster/frame title collision handling at minimap level.
- Spatial index is used for painting and publication, not for hit testing.
- `drop_offset`, `free_position` and `set_node_facts` walk all nodes (once per gesture or edit).
- Pictures were not rendered or looked at.
- `resolved: false` on a port and Blocked unresolved inputs are both shown in error tone; only the former adds `?`.
- Source boundary of the model crate checked: 19 files, 125 KB, 2829 lines (limits 32 / 256 KiB / 4000).

## Second round (source only, nothing compiled)

- Wire drop: typed `DagWireDrop`, `semio.dag.wire-drop/v1`; `graph.wire_end_hit`.
- Pointer hit tests go through the spatial index (`GraphEngine::hit_*` scope filled by `DagGraphState::scope_hits`).
- `dag_clearing_shift` + `view_shift_clearing`; `reorganize_selection`; Minimap title decluttering (no frame node kind exists in the DAG snapshot, so cluster titles only).
- Node text ink falls back to a readable one per fill (`dag_readable_on`): the theme inks reached only 3.3:1 (light, normal) down to 1.1:1 (light, selection exit).
- Picture test moved to the host crate (`board_dag_host_scene_pictures`): engine scene plus rows. Test `board_dag_model_pictures` replaced by `board_dag_model_clear_view`.
- Flow host: `🧾️node-facts` module (`set_presentation`), placement of an added widget on a free position.

Still open for the Flow host: somebody outside `FL/🖥️host` has to call `set_presentation`, `take_wire_drop_json`, `reorganize_selection`, `view_shift_clearing`; evaluation error messages, current values, port types and extension controls are not in the facts yet; `free_position` is not applied on paste or port growth.

## Third round: facts from evaluations (source only)

- New crate `semio-os-flow-host-node-facts` (`FL/🖥️host/🧾️node-facts`): names, port types and defaults, the declared control of the first unwired channel, missing extension, current values and evaluation errors; test `flow_host_node_facts`. Added to the root workspace members, so `Cargo.lock` gains an entry. The host glue is `🧾️node-facts/🏠️host-glue` in flow-host-core.
- Outcomes reach the canvas from a published or installed baseline, from display channels (`apply_eval_outputs_json`) and from node statuses; only nodes whose facts differ are touched.
- `FlowHost::settle_widgets(ids)` is applied on add and port growth. Paste is resolved in the Flow plugin (`✏️editor/📐️edit-rules`, `ContentEdit::paste`, fixed 96 × 60 footprint) without a host and still has to use it or real footprints.

## Round 4: the live evaluation path

- Browser: `🕸️NodeGraph/🔄️flow-session-sync` calls `session.applyEvalOutputsJson`; the wasm action calls `FlowHost::apply_eval_outputs_json`, so values and errors reach the facts there.
- `setNodeStatuses` in the browser goes through `DagInputApplication::commit` (paint state only), not `FlowHost::set_node_statuses`. Error messages arrive through the evaluation rows.
- An envelope with `channels: null` (recomputing) no longer blanks the facts; the previous values stay until the new rows arrive.
- `DagFrameWork::facts` counts nodes whose facts changed. Law: `FL/🖥️host/🧪️tests/🔬️unit/🧾️node-fact-publication-laws` (2,000 nodes, one slider). Not compiled or run.
- Unchanged: a snapshot resync still rebuilds the whole DAG (`rebuild_dag`); only the publication of facts is incremental.

## Round 5: incremental resync (replaces the "Unchanged" note of round 4)

When a resync happens (read, not run): the browser sends `synchronizeSnapshotJson` only when the snapshot text differs from the last one sent, so after committed edits and committed slider steps. Evaluation results arrive through `applyEvalOutputsJson`, not through a resync. Pointer moves are gesture steps on the session and the scene is deferred until the gesture ends.

- `DagGraphState::sync_engine` (`🕸️graph/🔁️engine-sync`) writes only the difference between the snapshot and the engine, keyed by widget id and wire id. Engine ids are stable; the spatial indices are keyed by reusable slots.
- A full build is left for construction and `replace_host_snapshot` (`FlowHost::rebuild_dag_anew`). `DagHost::sync_host_snapshot` serves every edit and resync. Reorganize, delete and interactive connect and disconnect use the same sync.
- Selection, hover and paint state now survive an edit; before, the rebuild cleared them.
- `DagFrameWork` counts `engine_nodes`, `engine_edges`, `filings`.
- Laws: `🧭️host/🧪️tests/🧩️incremental-sync` (fixed seed, 8 sequences of 60 edits against a fresh build; 2,000-node write counts).

Still linear in the graph per edit, as reads or cheap writes: parsing the snapshot JSON, projecting it to a DAG snapshot (`raw_dag_snapshot`, with a quadratic cycle check over wires), `refresh_node_facts`, `sync_from_dag` (also run on every drag pointer move), and the diff scan itself.

Not compiled or run.

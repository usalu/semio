# 🗺️ Draw Feature Matrix and Browser Coverage (2026-11-28)

Read-only audit of the Draw plugin. No source file was changed and no git command was run. The only written files are this report and scratch helpers under `🗑️generated`, which are removed afterwards.

## 🧭 Legend and Abbreviations

- `[P]` = `✏️s/🔌️plugins/🖍️draw/`
- `[A]` = `[P]🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/`
- `[E]` = `[A]✏️editor/` (editor app, `DrawingPlayApp`)
- `[M]` = `[E]🛂️manifest/🦀️.rs` (actions, utilities, keybindings, panels)
- `[V]` = `[A]👁️viewer/` (viewer app, `DrawingViewer`)
- `[IO]` = `[A]🚪️io/`
- `[B]` = `[P]🧪️tests/🌐️browser/` (plugin browser tests)
- `[H]` = `🌎️hub/🧩️compositions/🖍️draw/🧪️tests/` (hub guest scenarios)
- `[T]` = this ticket folder `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END/`
- Native law: `yes: <test name or file>` from `#[test]` / `test()` names and file contents. `no` means no test found.
- Browser journey: the registered journey `[B]🟦️.mjs` (run via `attest-draw-journeys-26.ts` for `en` and `de`), the viewer journey `[T]viewer-journey-26.mjs`, or the probes in `[T]🐍️draw-*.mjs` and `[T]probe-*.mjs`. Probe-only coverage is reported as `no` with the probe named.
- Known status: from `[T]📓️status.md` and the dated notes `[T]*-2026-11-2*.md`, `viewer-*.md`, and related files. Statuses are as recorded in the notes. Nothing was re-run for this audit.

## 📊 Matrix: Editor Commands (`app_commands!` table, 38 rows)

Source of the command table: `[E]🦀️.rs:94-133` (`DrawingCommand`). Palette rows: `[M]` builder calls listed per row. Every command is covered by the generic `every_command` fixture, wire round-trip and keyword law in `[E]🧪️tests/🔬️unit/⌨️command-laws/🦀️.rs:12,86,94,118,160` (all 38 variants verified). Only the extra specific laws are listed per row.

| Feature | Source | Native law | Browser journey | Known status |
|---|---|---|---|---|
| replaceDocument (internal) | `[E]🦀️.rs:95`; `[M]:375` | yes: `every_command` + wire; 1 ref in command-laws | no | none recorded |
| commitDocument (internal) | `[E]🦀️.rs:96`; `[M]:381` | yes: `every_command` + wire | no | none recorded |
| loadDocumentJson (`document-json`) | `[E]🦀️.rs:97`; `[M]:392` | yes: `every_command` + wire | no | none recorded |
| setActiveExample (palette example picker) | `[E]🦀️.rs:98`; `[M]:343-349`; `[A]📚️examples/🦀️.rs:18-25` | yes: `set_active_example_resolves_the_registered_catalogue` (`command-laws:221`), `registered_demo_source_parses_the_authored_emblem`, `registered_blank_starts_with_no_layers_or_assets` | yes: boot, picker options, blank switch, example switch (`🟦️.mjs`) | Demo to Blank stalls 8/8 after second store replacement (`second-replacement-admission-2026-11-27.md`, NOT fixed); archive loads slow: demo about 130 s, empty about 18 s (`📓️status.md` restage 13); `blank-switch-stall-2026-11-26.md` (no source fix) |
| setSelectedOpacity (inspector opacity) | `[E]🦀️.rs:99`; `[M]:399-404` | yes: `every_command` + window-laws | no | none recorded |
| engagementSubmit (engagement value) | `[E]🦀️.rs:100`; `[M]:405` | yes: `every_command` + wire | no | none recorded |
| addLayer (palette "Add Layer") | `[E]🦀️.rs:101`; `[M]:234-242` | yes: `add-layer/🧪️tests` (4 tests) + `every_command` | no (probe only: `🐍️draw-interact-probe.mjs` step 1; `probe-addlayer.mjs`) | arg-less palette row has no execute control, probe presses Enter (`📓️status.md` restage 13); panel-added layer latency and polygon job stop at step 864/960 (`panel-add-stall-2026-11-24.md`, lane held) |
| dropLayerKind (catalogue drop) | `[E]🦀️.rs:102`; `[M]:408-412` | yes: 1 ref in command-laws (`every_command`) | no | none recorded |
| moveLayer (layer drag reorder) | `[E]🦀️.rs:103`; `[M]:414-419` | yes: `🚚️move-layer/🧪️tests/🔬️unit` (1 test: `layer_drop_fixtures`) | no | none recorded |
| deleteLayer | `[E]🦀️.rs:104`; `[M]:421-426` | yes: 3 refs in editor tests + `every_command` | no (probe only: `probe-panel-layers.mjs`) | none recorded |
| duplicateLayer | `[E]🦀️.rs:105`; `[M]:428-433` | yes: 2 refs (`schema/mutations` + command-laws) | no (probe only: `probe-clipboard.mjs`) | none recorded |
| toggleLayerVisible | `[E]🦀️.rs:106`; `[M]:435-440` | yes: 1 ref (command-laws) | no | none recorded |
| combineBoolean (palette, boolean ops union/intersection/difference/xor) | `[E]🦀️.rs:107`; `[M]:246-268` | yes: `🔀️combine-boolean/🧪️tests/🔬️unit` (3 tests: `drawing_boolean_command_fixtures`) | no | none recorded |
| patchLayer (property field edit) | `[E]🦀️.rs:108`; `[M]:442-450` | yes: `🩹️patch-layer` tests (6 tests) + `field_history_fixtures_admit_only_changed_facets` | no | none recorded |
| patchLayers (multi-layer edit) | `[E]🦀️.rs:109`; `[M]:452-457` | yes: 2 refs (command-laws + properties selection) | no | none recorded |
| setCamera (editor, `camera`; in-manifest hidden) | `[E]🦀️.rs:110`; `[M]:477` | yes: 1 ref (`window-laws`) | no (editor); viewer yes (see viewer rows) | none recorded |
| setCameraZoom (`camera-zoom`) | `[E]🦀️.rs:111`; `[M]:479-480` | yes: 1 ref (command-laws) | no | none recorded |
| engagementInput (engagement field) | `[E]🦀️.rs:112`; `[M]:475-476` | yes: command-laws + `window` config test | no | none recorded |
| canvasPointerDown (canvas press, starts tool) | `[E]🦀️.rs:113`; `[M]:458` | yes: 2 refs; utility-laws + canvas-tool tests (`TracePointerJob`, marquee tests) | yes: rectangle drag in `🟦️.mjs` (mouse down) | none recorded; drag commit fixed via per-window utility map (`📓️status.md` restage 12) |
| canvasPointerMove (drag / hover) | `[E]🦀️.rs:114`; `[M]:466` | yes: 1 ref + utility-laws | yes: rectangle drag (mouse move, 8 steps) | none recorded |
| canvasPointerUp (commit gesture) | `[E]🦀️.rs:115`; `[M]:460` | yes: 1 ref + window-laws | yes: rectangle drag (mouse up commits layer) | `pointer-up-publication-2026-11-23.md`, `pointer-move-work-loan-2026-11-23.md` (fix status not re-verified) |
| canvasDoubleClick (enter group / text edit) | `[E]🦀️.rs:116`; `[M]:462` | yes: 2 refs (command-laws, viewer tests) | no | none recorded |
| canvasCommitDraft (Enter, commits pen/polygon draft) | `[E]🦀️.rs:117`; `[M]:464` | yes: 1 ref (command-laws) | no | none recorded |
| canvasEscape (Escape, cancels draft) | `[E]🦀️.rs:118`; `[M]:468-474` | yes: 3 refs (`command-laws`, gesture-jobs test) | no | none recorded |
| exportDocument (palette "Export Drawing", format png/pdf/svg) | `[E]🦀️.rs:119`; `[M]:353-373`; `[E]🎮️commands/📤️export-document/🦀️.rs:1-25` | yes: `export_terminal_handoffs_charge_the_original_turn` (10 tests in export folders) + `export_proof_joins_the_retained_factory_contract` (`command-laws:244`) | yes: PDF only (`🟦️.mjs` `exportPdf`: before.pdf, drawing.pdf, reopened.pdf; 1 page, pixels differ). SVG and PNG not browser-verified | PDF works end to end (`📓️status.md` session 3, 14:15 restage 15; export noop fixed in guest completion witness, `export-noop-2026-11-23.md`). Known PDF limits: Helvetica only, no font embedding, gradient alpha folded into opacity, group transforms not composed (`📓️status.md` session 3) |
| editSelection (palette "Arrange Selection") | `[E]🦀️.rs:120`; `[M]:269-293` | yes: `🎛️edit-selection/🧪️tests` (17 tests) | no | none recorded |
| editPath (Node Edit) | `[E]🦀️.rs:121`; `[M]:294-301` | yes: `🧵️simplify` + `retained_path_simplification_shared_cases` (8 refs) | no | none recorded |
| editFill (Fill Edit) | `[E]🦀️.rs:122`; `[M]:302-309` | yes: 7 refs (`command-laws`, utility-laws, properties selection) | no | none recorded |
| deleteSelection (Delete / Backspace) | `[E]🦀️.rs:123`; `[M]:310-316`, keys `[M]:533-534` | yes: `✂️delete-selection/🧪️tests` (4 tests: `multi_path_deletion_preserves_style_and_is_reversible`) | no | none recorded |
| nudgeSelectionLeft (arrow) | `[E]🦀️.rs:124`; `[M]:318-320`, key `[M]:535` | yes: `🕹️nudge-selection/🧪️tests` (6 tests, `selected_ancestor_owns_descendant_movement_once`) | no | none recorded |
| nudgeSelectionLeftFast (shift+arrow) | `[E]🦀️.rs:125`; `[M]:321-323`, key `[M]:536` | yes: same nudge folder | no | none recorded |
| nudgeSelectionRight (arrow) | `[E]🦀️.rs:126`; `[M]:324-326`, key `[M]:537` | yes: same nudge folder | no | none recorded |
| nudgeSelectionRightFast (shift+arrow) | `[E]🦀️.rs:127`; `[M]:327-329`, key `[M]:538` | yes: same nudge folder | no | none recorded |
| nudgeSelectionUp (arrow) | `[E]🦀️.rs:128`; `[M]:330-332`, key `[M]:539` | yes: same nudge folder | no | none recorded |
| nudgeSelectionUpFast (shift+arrow) | `[E]🦀️.rs:129`; `[M]:333-335`, key `[M]:540` | yes: same nudge folder | no | none recorded |
| nudgeSelectionDown (arrow) | `[E]🦀️.rs:130`; `[M]:336-338`, key `[M]:546` | yes: same nudge folder | no | none recorded |
| nudgeSelectionDownFast (shift+arrow) | `[E]🦀️.rs:131`; `[M]:339-341`, key `[M]:547` | yes: same nudge folder | no | none recorded |
| importImage (PNG/JPEG via file open, hidden from palette) | `[E]🦀️.rs:132`; `[M]:243-244`; `[E]🎮️commands/📥️import-image/🦀️.rs:14` | yes: `🧵️admission` (9 tests, `retained_image_import_shared_cases`) | no | none recorded; the file-open `accept` string also lists `image/jpeg`, decode path not checked by the audit |

## 📊 Matrix: Utilities (utility bar, `window_kind_utilities`)

Source: `[M]:488-499` (utility definitions), `[M]:500-505` (window utility list and initial `selectDirect`). The browser journey uses only `shapeRect`.

| Feature | Source | Native law | Browser journey | Known status |
|---|---|---|---|---|
| selectDirect (initial utility, pick) | `[M]:490`, `[M]:505` | yes: 5 tests (`paged_native_drawing_snapshot_direct_layer_footprint_matches_actual_re`, `caller-funded scene paint equals direct path preparation`) | no (default utility, not pressed in journey) | none recorded |
| selectMarquee | `[M]:488` | yes: 6 tests (`node_marquee_collects_snapshot_bound_anchors_in_bounded_steps`, `marquee_maximum_plus_one_faults_without_unbounded_growth`) | no | none recorded |
| selectLasso | `[M]:489` | yes: 9 tests (`lasso_polygon_shared_cases`, `lasso containment follows the polygon, including concave boundaries`) | no | none recorded |
| editNodes (Edit Nodes) | `[M]:491` | yes: 7 refs (`🧰️utility-laws`, `🎛️selection-laws`); no named test | no | none recorded |
| pen (freehand/path draft) | `[M]:492` | yes: 2 tests (`a_pen_draft_commits_one_path_layer_as_one_transaction`, `repeated_pen_and_polygon_drafts_keep_distinct_layers_and_transactions`) | no (`probe-paint-shots.mjs` draws ellipse, polygon, rect only) | none recorded |
| shapeRect (Rectangle) | `[M]:493`; `[M]:511-513` window utilities | yes: 10 tests (`original_operation_receives_addressed_rectangle`, `shape_rect_drag_commits_with_the_per_window_utility_map_alone`) | yes: `🟦️.mjs` presses utility three times (aria-pressed true/false/true), drags a rectangle and checks `layers +1`; undo/redo after it | drag commit fixed by per-window utility map (`📓️status.md` restage 12, 02:10); later restage 13 `committed: true` |
| shapeEllipse | `[M]:494` | yes: 8 tests (`ellipse centers preserve rotation, radius correction and sweep direction`) | no (`probe-paint-shots.mjs` adds ellipse, no journey) | none recorded |
| shapeLine (Line) | `[M]:495` | yes: 3 refs, `utility-laws` only, no named test | no | none recorded |
| shapePolygon | `[M]:496` | yes: 4 tests (`lasso_polygon_shared_cases`, `lasso_samples_yield_and_select_the_polygon_instead_of_its_rectangle`) | no (`probe-paint-shots.mjs`) | none recorded |
| booleanCombine (Boolean utility) | `[M]:497` | yes: 2 refs, `utility-laws` only | no | none recorded |
| trace (Nachzeichnen, image trace) | `[M]:498` | yes: 25 tests (`painted_scenes_actual_image_trace_documents_keep_native_coordinates_and_shared_s`) | no | none recorded; `traceThreshold`/`traceSimplify` option names have no direct test name (covered via trace suites) |
| transformMove (Pan) | `[M]:499` | yes: 2 refs, `utility-laws` only; viewer `setCamera` tests cover pan/zoom camera | no | none recorded |

## 📊 Matrix: Keyboard and Clipboard

| Feature | Source | Native law | Browser journey | Known status |
|---|---|---|---|---|
| Undo (mod+z) | `[M]:529` | yes: `path_algorithms_shared_cases_and_semantic_undo`, `stroke_fields_preserve_appearance_and_undo` | yes: `🟦️.mjs` press `z` after rectangle, layers back to before | undo confirmed `undone: true` (`📓️status.md` restage 12) |
| Redo (mod+shift+z) | `[M]:530` | yes: undo/redo laws above | yes: `🟦️.mjs` press `Shift+z` | confirmed in journey |
| Escape (canvasEscape) | `[M]:531` | yes (see command row) | no | none recorded |
| Enter (canvasCommitDraft) | `[M]:532` | yes (see command row) | no | none recorded |
| Delete / Backspace (deleteSelection) | `[M]:533-534` | yes (see command row) | no | none recorded |
| Arrow nudges (8 keys, plain and shift) | `[M]:535-547` | yes (see nudge rows) | no | none recorded |
| Copy (mod+c) | `[E]📋️clipboard/` (`copy_fragment` `[E]🖥️play-app/🦀️.rs:235`) | yes: 32 refs; `📋️clipboard/🧪️tests/🪟️runtime`, `🔬️unit/🟦️.ts` | yes: `🟦️.mjs` copy after selecting orange layer, then paste, then cut (layers +1, back to before) | `clipboard-2026-11-24.md`: copy never finishes in browser guest r36 (root not proven); `clipboard-fix-2026-11-25.md`: three causes fixed (row-id selection pruning, etc.); no green post-fix run recorded in the notes read |
| Paste (mod+v) | `[E]📋️clipboard/`, `[E]🖥️play-app/🦀️.rs:235-238` | yes: clipboard metadata and job tests | yes: as above | as copy |
| Cut (mod+x) | `[E]🖥️play-app/🦀️.rs:239` (`cut_operations`) | yes: clipboard tests | yes: as above (layers back to before) | as copy |
| Duplicate via Layers panel | `[E]🎮️commands/📋️duplicate-layer` | yes: 2 refs | no (probe only: `probe-clipboard.mjs`) | none recorded |

## 📊 Matrix: Panels, Workspace, Examples, Locale

| Feature | Source | Native law | Browser journey | Known status |
|---|---|---|---|---|
| Layers panel ("Artifact" / "Dokument", `framework.panel.artifact`) | `[E]📌️panels/🗂️layers/🦀️.rs:38`; body dispatch `[E]🖥️play-app/🦀️.rs:34` | yes: 12 tests (`drawing_layers_manifest_layer_kinds_owner_wire_law`, `encoded image layers preserve every blend mode above a painted path`) | yes: `🟦️.mjs` opens panel, sees "Add Path", selects emblem-orange row (selected 1) | none recorded |
| Catalogue panel (`framework.panel.catalogue`) | `[E]📌️panels/🛍️catalogue/🦀️.rs:33`; `[E]🖥️play-app/🦀️.rs:35` | yes: 10 tests (catalog initializer and font catalog laws); no test named for the panel body | yes: `🟦️.mjs` opens panel, sees "Path" | `panel-add-stall-2026-11-24.md` (add-from-panel stalls) |
| Inspection / Properties panel (`framework.panel.inspection`) | `[E]📌️panels/🔍️properties/🦀️.rs:27`; `[E]🖥️play-app/🦀️.rs:36` | yes: 15 tests (`all_inspector_blend_modes_preserve_other_fields_and_undo`, `inspector_selection_fixtures`, `fill_rule_inspector_preserves_choice_mixed_state_and_lock`) | yes: `🟦️.mjs` checks `drawing-inspector` exists; no field edited | none recorded |
| Sync / folder card (persist, attach, detach, saved status) | framework `framework.sync.folder` (host shell; not in `[E]`) | no | yes: `🟦️.mjs` attach folder, detach / reattach, `waitSaved`, persisted event-log growth | `folder-binding-2026-11-24.md` (session re-run effect, "unsaved" after acknowledged write); `reload-restore-2026-11-24.md` (reload fixed in r36, 13 of 13 runs) |
| Reload restore (persisted document replay) | `[E]🖥️play-app/🦀️.rs` `build_document_store_owners` (`drawing_document_store_owners`) | yes: `drawing_document_catalog_replays_persisted_history` (`[E]💾️store-preparation/🏭️member/🧪️.rs`) | yes: `🟦️.mjs` reload then reconnect then layers and PDF pixels equal | time-travel replayed edits are unverified (`reload-restore-2026-11-24.md`) |
| Example: Demo | `[A]📚️examples/🎬️demo/`; `[A]📚️examples/🦀️.rs:20` | yes: `registered_demo_source_parses_the_authored_emblem` | yes: boot shows `emblem-orange` layer (`🟦️.mjs`) | slow archive load (about 130 s in browser, `📓️status.md` restage 13); example-load-latency notes `example-load-latency-2026-11-26.md` |
| Example: Blank Drawing | `[A]📚️examples/🦀️.rs:21-24` | yes: `registered_blank_starts_with_no_layers_or_assets` | yes: switch to blank, layers 0, selected 0 (`🟦️.mjs`) | Demo to Blank stalls 8/8 on second replacement (`second-replacement-admission-2026-11-27.md`); the journey may hang here |
| Example: "No example" (empty option, UI label only) | `[B]🔣️.json` `emptyExample` | no | no (only asserted as an option label in `🟦️.mjs`; loaded by `🐍️draw-interact-probe.mjs` step 10) | ~18 s load (`📓️status.md` restage 13) |
| Locale English | `LocalizedLabel::native` in `[M]` (bilingual labels inline) | yes: `io_descriptors_match_neutral_fixture`, `drawing selection status projects bilingual live counts` | yes: `🟦️.mjs` `en` (attest runs en then de); viewer en | `📓️status.md`: viewer en and de PASS (2026-11-27) |
| Locale German | same | yes: `ungroup_control_appears_for_editable_groups_in_both_languages` and other `de` laws | yes: `🟦️.mjs` `de`, viewer de | as English; latest full editor journey pass not recorded after 11-26 |
| Layout (single canvas window + panels, `edit` mode) | `[E]🎭️modes/✏️edit/🦀️.rs:19-20` | no | yes: boot path uses the layout | none recorded |

## 📊 Matrix: Object Properties and Arrangement (no browser journey)

| Feature | Source | Native law | Browser journey | Known status |
|---|---|---|---|---|
| Stroke width, caps, joins, dash | `[M]:166-170` (field options) | yes: `strokeDash`, `strokeCap`, `strokeJoin` in 3 to 4 test files | no | none recorded |
| Fill and stroke color, enable flags | `[M]:164-167` | yes: `fill`/`stroke` tests in `🧬️schema` mutations (2) | no | none recorded |
| Fill rule (evenodd / nonzero) | `[M]:163` | yes: `authored_fill_rules_survive_pack_and_reach_paint_picking_and_export`, `fill_rule_inspector_preserves_choice_mixed_state_and_lock` | no | none recorded |
| Blend mode and isolation | `[M]:160-162` | yes: 129 refs; `all_inspector_blend_modes_preserve_other_fields_and_undo` | no | none recorded |
| Opacity (per layer, `setSelectedOpacity`) | `[M]:157`, `[M]:399-404` | yes: `window-laws` + command-laws | no | none recorded |
| Visible / locked toggles | `[M]:158-159` | yes: 19 names matching `visible`/`locked` (heuristic) | no | none recorded |
| Transform (x, y, scale, rotation, shear) | `[M]:172-178` | yes: `neutral_affine_matrices_roundtrip_without_losing_shear_or_collapsed_ax`, `world dragging preserves local scale and rotation under nested transforms` | no | none recorded |
| Rotation degrees field | `[M]:178` | yes: 2 refs | no | none recorded |
| Text (name, content, size, font family) | `[M]:134-136` | yes: text schema and font catalog tests (about 40 names) | no | none recorded |
| Image asset (key, width, height) | `[M]:137-139` | yes: image asset and retained image tests (30 names) | no | none recorded |
| Rectangle, ellipse, polygon point fields | `[M]:140-156` | yes: ellipse and polygon geometry tests | no | none recorded |
| Boolean operations (union, intersection, difference, xor) | `[M]:256-261` | yes: boolean painted-scene tests (33 names) | no | none recorded |
| Arrange: group | `[M]:275-278` | yes: 30 names (`Draw ordered deep group forest without recursive SQL traversal`) | no | none recorded |
| Arrange: duplicate, delete, ungroup | `[M]:277-279` | yes: `ungroup_matches_shared_structure_transform_and_selection_cases`, `ungroup_refuses_explicit_isolation_even_at_normal_blend_and_unit_opacity` | no | none recorded |
| Z-order (bring forward/backward, to front/back) | `[M]:280-283` | yes: 5 to 6 refs in `🎛️edit-selection` and properties tests | no | none recorded |
| Align (6 ops) | `[M]:284-289` | yes: 3 to 8 refs in `🎛️edit-selection` and `📏️arrangement` | no | none recorded |
| Distribute (horizontal, vertical) | `[M]:290-291` | yes: 3 to 6 refs in `📏️arrangement` | no | none recorded |
| Path simplify (`traceSimplify`) | `[M]:180`, `editPath` | yes: `retained_path_simplification_shared_cases` | no | none recorded |

## 📊 Matrix: Import and Export Formats

Evidence: `[E]🦀️.rs:204-213` (`drawing_io()` with `export_formats: Vec::new()` at line 209, `import_formats` empty at line 210). Real formats are declared by the `exportDocument` arg (PNG/PDF/SVG, `[M]:360-371`) and the owned export factory `[IO]📤️export/📦️owned/🦀️.rs:68` (`png`, `svg`, `pdf`, `dxf`, `dwg`). `[IO]📤️export/🦀️.rs:149-160` wires `dwg` and `dxf` modules. Foreign `dxf`/`dwg` serializers return `owned_only_refusal` (`[IO]📤️export/🧵️serializers/🗿️artifacts/📐️dxf/🔖️r12/✳️any/🦀️.rs:17`, `🖊️dwg/🔖️ac1018/✳️any/🦀️.rs:17`).

| Feature | Source | Native law | Browser journey | Known status |
|---|---|---|---|---|
| Export PNG (width, height, transparent) | `[M]:353-371`; `[IO]📤️export/🧵️serializers/🗿️artifacts/📷️png/🔖️1.2/✳️any/🦀️.rs` | yes: 16 names (`drawing_image_data_uri_controls_png_and_base64_while_preserving_original_owner`, `drawing_compressed_png_original_funding`) | no | UI option exists; no browser export test (only PDF downloads checked); PNG raster path shared with `DocumentRasterJob` |
| Export PDF 1.4 | `[M]:364`; `[IO]📤️export/🧵️serializers/🗿️artifacts/📖️pdf/🔖️1.4/✳️any/🦀️.rs` | yes: 15 names (`pdf_write_neutral_styles_match_pdfium_and_exact_physical_close`, `pdf_write_interruptions_and_refusals_keep_original_candidate_until_funded_close`) | yes: `🟦️.mjs` PDF download checked by `🔮️oracle.mjs` (`assertPdfPainting`, `assertPdfDifference`) | works (`📓️status.md` session 3); "Helvetica only, no embedding" limit |
| Export SVG | `[M]:365`; `[IO]📤️export/🧵️serializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/🦀️.rs` | yes: 37 names (`editable_svg_paths_match_neutral_geometry`, `svg_write_shared_image_matches_foreign_png_and_original_lease`) | no | Not browser-verified. Oracle rationale in `[P]🔮️oracles/🔣️.json:37` says SVG is the only real carrier Draw exports, which contradicts the working PDF export in the notes; reconcile the oracle text |
| Export DXF R12 | `[IO]📤️export/🧵️serializers/🗿️artifacts/📐️dxf/🔖️r12/✳️any/🦀️.rs`; owned factory `[IO]📤️export/📦️owned/🦀️.rs:68,90,234` | no (only a doc-comment mention, no law) | no | Not offered by the `exportDocument` UI (manifest lists png/pdf/svg). Foreign path refuses; owned path only. `[A]🔬️probes/📖️reader/📦️packages/🦀️rust/Cargo.toml:9` calls dwg/dxf/pdf/png export "confirmed stubs" (pre-PDF status; treat as unverified) |
| Export DWG AC1018 | `[IO]📤️export/🧵️serializers/🗿️artifacts/🖊️dwg/🔖️ac1018/✳️any/🦀️.rs`; owned factory `[IO]📤️export/📦️owned/🦀️.rs:68,235` | no | no | Same as DXF: unexposed, no law |
| Export JSON (rfc8259 document) | `[A]🚪️io/📤️export/🧵️serializers/🗿️artifacts/🔣️json/🔖️rfc8259/✳️any/🦀️.rs` | yes: `drawing_mutation_admission_fixture_matches_native_dispositions`, JSON round trip laws (5 names) | no | none recorded |
| Export pack (`artifact:out`, `encode_pack`) | `[E]🖥️play-app/🦀️.rs:221-232` | yes: `authored_fill_rules_survive_pack_and_reach_paint_picking_and_export`, pack laws | no | none recorded |
| Export vector port (`vector:out`, SVG-like) | `[E]🖥️play-app/🦀️.rs:221-225` | yes: `drawing_vector_out_port` port laws | no | none recorded |
| Export TXT | not implemented in Draw (`grep` finds only `stdio-txt-schema-26.md` for stdio) | no | no | Not present in Draw (no action, no serializer) |
| Import PNG (file open, `importImage`) | `[E]🎮️commands/📥️import-image/🦀️.rs:14` | yes: 9 tests (see `importImage` row) | no | `accept` string lists png and jpeg |
| Import SVG (deserializer) | `[IO]📥️import/🧩️deserializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/📄️document/🦀️.rs` (`🦀️.rs:25-28` of import module) | yes: 34 names in SVG deserializer tests (`SVG native import consumes decoded attribute owners directly`) | no | No command or UI entry. Library route only. Gap if SVG import is a product requirement |
| Import JSON / pack (`loadDocumentJson`, `document-json`) | `[E]🦀️.rs:97`; `[M]:392-398` | yes: `drawing_mutation_admission_fixture` and load tests | no | none recorded |
| Clipboard fragment (copy and paste between documents) | `[E]🖥️play-app/🦀️.rs:235` | yes: 32 refs | yes: copy and paste inside one document (`🟦️.mjs`) | see Copy/Paste rows |

## 📊 Matrix: Viewer (DrawingViewer, `[V]`)

Command table: `[V]🦀️.rs:47-64` (enum), `[V]🦀️.rs:78-84` (ids), `[V]🦀️.rs:134-140` (dispatch), `[V]🦀️.rs:215-221` (host-only publication contracts). Viewer journey: `[T]viewer-journey-26.mjs` (`en` and `de`).

| Feature | Source | Native law | Browser journey | Known status |
|---|---|---|---|---|
| Viewer mode switch (Editor / Viewer buttons, `playground.navbar.roles`) | `[T]viewer-journey-26.mjs:63-104` | no (shell) | yes: `viewer-journey-26.mjs` (en, de) | `viewer-26.md`: en and de pass; `viewer-25.md` earlier |
| Viewer setCamera (pan and wheel zoom, `camera`) | `[V]🦀️.rs:47,134-145` | yes: `drawing_viewer_camera_is_declared_with_only_local_window_publication`, `drawing_viewer_camera_payload_validation_matches_the_host_shape`, `drawing_viewer_camera_refuses_stale_or_wrong_windows`; `drawing_viewer_camera_ownership_and_restore` is one of the 3 failing tests | yes: wheel zoom changes painted pixels (`viewer-journey-26.mjs` `viewer-wheel-zoom`) | 3 failing viewer unit tests on 2026-11-27 (`viewer-tests-2026-11-27.md`): stale key-order expectation, host-event routing actor, `camera` payload sent as String. Fix not recorded in notes read |
| Viewer canvasPointerDown / Move / Up | `[V]🦀️.rs:52-56`, `[V]🦀️.rs:215-217` | yes: `drawing_viewer_canvas_declares_every_action_its_surface_dispatches`, `drawing_viewer_host_input_commands_publish_nothing` | no | host-only no-ops (`viewer-actions-2026-11-26.md`), no pan by drag in viewer |
| Viewer canvasDoubleClick | `[V]🦀️.rs:58`, `[V]🦀️.rs:218` | yes: 2 refs (viewer unit) | no | host-only no-op |
| Viewer canvasDragOver / canvasDragLeave / canvasDrop | `[V]🦀️.rs:60-64`, `[V]🦀️.rs:219-221` | yes: 1 ref each (viewer unit, declared host-only) | no | host-only no-op; drop of layers into viewer not implemented |
| Viewer restore (editor back, camera restored, independent viewer cameras) | `[T]viewer-journey-26.mjs:113-120` | yes: `viewer cameras are independent and restore from the same neutral trace` | yes: `editor-restored` step | pass per `viewer-26.md` |
| Viewer served-core hash check (receipt and cores, `fetch` + SHA-256) | `[T]viewer-journey-26.mjs:121-135` | no (browser) | yes: `viewer-journey-26.mjs` (served response hash equals pinned core) | pass per `viewer-26.md` |

## 📊 Matrix: Runtime, Persistence and Verification Infrastructure

| Feature | Source | Native law | Browser journey | Known status |
|---|---|---|---|---|
| Guest boot and paint (canvas shows Demo emblem) | `[E]🖥️play-app/🦀️.rs` `render_drawing_body` (line 19) | yes: `drawing_canvas_window_ownership_runtime_isolates_reloads_and_restores_` | yes: `🟦️.mjs` boot (bootPixels, orange >=200 px) | boot refusal `boot-semantic-refusal-2026-11-23.md` (not fixed then; later boots pass per status restage 13) |
| Undo across reload | `[E]🖥️play-app/🦀️.rs` | no named test located | no | open per `reload-restore-2026-11-24.md` (time-travel replay unverified) |
| Job cancellation | framework job path | yes: `job-funds` (17 pass) | no | `job-cancellation-2026-11-24.md`: cancel retry added, Rust not compiled at that time; r35 shows cancel passing |
| Native build and test (Rust, 54 failing) | `[E]🧪️` and `🔨️modules/🏠️host` | n/a | n/a | session 3 (2026-09-18): 201 pass / 54 documented harness-debt failures. `native-green-2026-11-28.md`: workspace `check` green; editor-tool lib tests green. `editor-tests-carve-2026-11-28.md`: carve does not lower peak memory |
| Host memory (final component link, native tests) | host | n/a | n/a | `host-memory-blocker-2026-11-27.md`: fseventsd leak blocks final component and native crates; needs `sudo killall fseventsd` or reboot. Blocks fresh E2E run |
| TypeScript test gate | `[P]📦️packages/🟦️typescript/📜️script.ts` | n/a | n/a | `ts-2026-11-26.md`: 91 files, 824 to 832 tests, strict tsc 0 errors |

## 🧮 Counts

- Editor commands (`app_commands!`): 38 rows. Native law: 38 of 38 (`every_command`). Browser journey: 5 of 38 directly (`setActiveExample`, `canvasPointerDown`, `canvasPointerMove`, `canvasPointerUp`, `exportDocument` PDF). `addLayer` is probe-only. `setCamera` is covered in the viewer only.
- Utilities: 12 rows. Native: 12 of 12 (named tests for 8, refs only for 4). Browser: 1 of 12 (`shapeRect`).
- Keyboard and clipboard: 10 rows. Browser: 5 (undo, redo, copy, paste, cut). Native: 10 of 10 (duplicate via refs only).
- Panels and workspace: 11 rows. Browser: 10 (all except the "No example" option, which is asserted only as a label). Native: 8 of 11 (no test for folder card, "No example", layout).
- Import and export formats: 13 rows. Browser: 1 (PDF export) plus clipboard paste counted under keyboard. Native: 10 (PNG, PDF, SVG, JSON, pack, vector port, PNG import, SVG import, JSON or pack load, clipboard fragment). No law and not exposed or not implemented: 3 (TXT, DXF, DWG).
- Viewer: 7 rows. Browser: 4 (mode switch, setCamera wheel zoom, restore, served-core hash). Native: 7 of 7 have named or referenced laws; the three host-only pointer and drag rows have no browser coverage.
- Object properties and arrangement: 18 rows. Browser: 0. Native: 18 of 18 (several heuristic, see caveats).
- Runtime and infrastructure: 6 rows. Blocked or open on 2026-11-27 notes (memory, Demo to Blank stall, time-travel reload).

## 🚧 Uncovered or Broken

Features with no browser coverage, or with a known fault in the notes, grouped into six work packages. Each package lists the files involved. The browser journey file `[B]🟦️.mjs` and the viewer journey `[T]viewer-journey-26.mjs` are the main places to extend.

### WP1: Example Switching and Editor Boot Latency

Scope: Demo to Blank stall (8/8, second replacement admission zero progress), archive load latency (demo about 130 s, empty about 18 s), arg-less `addLayer` palette row with no execute control, panel-add lane stall at polygon step 864 or 960.
Features: setActiveExample, addLayer, "No example" option, Demo and Blank load.
Files:
- `[E]🎮️commands/🖼️set-active-example/🦀️.rs`, `[A]📚️examples/🦀️.rs`, `[A]📚️examples/🎬️demo/🦀️.rs`
- `[E]🎮️commands/➕️add-layer/🦀️.rs`, `[E]🖥️play-app/🦀️.rs`
- `[B]🟦️.mjs` (blank and example steps), `[B]🔣️.json` (`emptyExample`, `blankExample`)
- `[T]probe-blank-switch.mjs`, `[T]blank-switch-matrix.sh`, `[T]probe-example-latency.mjs`, `[T]probe-lane-trace.mjs`, `[T]🐍️draw-interact-probe.mjs`
- Notes: `[T]second-replacement-admission-2026-11-27.md`, `[T]blank-switch-stall-2026-11-26.md`, `[T]example-load-latency-2026-11-26.md`, `[T]panel-add-stall-2026-11-24.md`

### WP2: Clipboard, Layers and Properties Edits in the Browser

Scope: copy, paste and cut are in the journey but the fix is not re-verified; no browser step for duplicate, delete layer, toggle visibility, move (drag), patch layer, patch layers, or any Properties field edit. Layers row select only.
Features: duplicateLayer, deleteLayer, toggleLayerVisible, moveLayer, dropLayerKind, patchLayer, patchLayers, setSelectedOpacity, engagementInput, engagementSubmit, Properties panel fields.
Files:
- `[E]📋️clipboard/` (job, metadata, runtime), `[E]🖥️play-app/🦀️.rs:235-239`
- `[E]🎮️commands/📋️duplicate-layer/`, `[E]🎮️commands/🗑️delete-layer/`, `[E]🎮️commands/👁️toggle-layer-visible/`, `[E]🎮️commands/🚚️move-layer/`, `[E]🎮️commands/📥️drop-layer-kind/`, `[E]🎮️commands/🩹️patch-layer/`, `[E]🎮️commands/🧵️patch-layers/`, `[E]🎮️commands/🌫️set-selected-opacity/`, `[E]🎮️commands/🧭️engagement-input/`, `[E]🎮️commands/📤️engagement-submit/`
- `[E]📌️panels/🗂️layers/🦀️.rs`, `[E]📌️panels/🔍️properties/🦀️.rs`
- `[B]🟦️.mjs`, probes `[T]probe-clipboard.mjs`, `[T]probe-panel-layers.mjs`, `[T]probe-clipboard-trace.mjs`
- Notes: `[T]clipboard-2026-11-24.md`, `[T]clipboard-fix-2026-11-25.md`, `[T]lost-selection-2026-11-24.md`, `[T]folder-binding-2026-11-24.md`

### WP3: Canvas Tools, Gestures and Keyboard Commands

Scope: all utilities except shapeRect have no browser step (pen, ellipse, line, polygon, marquee, lasso, direct select, edit nodes, boolean combine, trace, pan). Escape, Enter, double-click, Delete, Backspace, arrows, editPath, editFill, combineBoolean are native only. `shapeLine`, `booleanCombine`, `transformMove`, `editNodes` have only utility-law refs, no named tests.
Files:
- `[E]🖐️gesture-owners/🦀️.rs`, `[E]🕹️interaction/`, `[E]🧪️tests/🔬️canvas-tool/🦀️.rs`
- `[E]🎮️commands/🖱️canvas-pointer-down/` (tool-context, canvas-tool, trace-pointer-job)
- `[E]🎮️commands/🕹️nudge-selection/`, `[E]🎮️commands/🔀️combine-boolean/`, `[E]🎮️commands/✏️edit-path/`, `[E]🎮️commands/🎨️edit-fill/`, `[E]🎮️commands/🚪️canvas-escape/`, `[E]🎮️commands/🖱️canvas-double-click/`, `[E]🎮️commands/✅️canvas-commit-draft/`
- `[M]:488-499` (utilities), `[M]:529-547` (keys)
- Probes `[T]probe-utility.mjs`, `[T]probe-gesture-steps.mjs`, `[T]probe-paint-shots.mjs`, `[T]probe-rect-lean.mjs`
- Browser: add steps to `[B]🟦️.mjs` (or a sibling journey) for pen, ellipse, line, polygon, marquee and keys

### WP4: Export and Import Formats

Scope: PNG and SVG exports have no browser test; DXF and DWG are not exposed in UI and have no native law (stub-like); SVG import has no command or UI route; importImage (PNG/JPEG) has no browser test; PDF limits (Helvetica only, no embedding, group transforms not composed, gradient alpha folded).
Files:
- `[E]🎮️commands/📤️export-document/🦀️.rs`, `[M]:353-373` (format arg)
- `[IO]📤️export/🦀️.rs:149-160` (dwg and dxf module wiring), `[IO]📤️export/📦️owned/🦀️.rs:68,86-90,230-245`
- Serializers: `[A]🚪️io/📤️export/🧵️serializers/🗿️artifacts/{📷️png,🎨️svg,📖️pdf,📐️dxf,🖊️dwg,🔣️json}/`
- `[IO]📥️import/🧩️deserializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/📄️document/🦀️.rs`, `[E]🎮️commands/📥️import-image/🦀️.rs:14`
- Browser oracle: `[B]🔮️oracle.mjs`, `[B]🔮️check.mjs`, `[B]🔮️cases.json`, `[B]🔣️.json` (`export`), `[P]🔮️oracles/🔣️.json`
- Probes `[T]🐍️draw-export-probe.mjs`, `[T]probe-pdf-compare.mjs`, `[T]probe-export-noop.mjs`
- Notes: `[T]export-noop-2026-11-23.md`, `[T]final-export-audit.md`, `[T]pdf-oracle-portability-2026-11-20.md`, `[T]svg-original-funding.md`, `[T]export-frame-and-transport-funding.md`

### WP5: Viewer Parity and Viewer Unit Debt

Scope: three failing viewer unit tests (2026-11-27), host-only pointer and drag verbs with no browser coverage, viewer pan is camera-only, drop not implemented. Editor `window_ownership_tests` has the same stale key-order expectation.
Files:
- `[V]🦀️.rs:47-64,134-145,215-221`
- `[V]🎭️modes/👁️view/🪟️windows/🖼️canvas/🦀️.rs`, `[V]🎭️modes/👁️view/🪟️windows/🖼️canvas/🎚️config/🧪️tests/🔬️unit/🦀️.rs`
- `[V]🧪️tests/🔬️unit/🦀️.rs`, the editor window-ownership test file (`window_ownership_tests::set_mutation_wire_is_the_flat_tagged_record`, named in `[T]editor-tests-carve-2026-11-28.md`)
- Browser: `[T]viewer-journey-26.mjs`, `[T]viewer-paint-26.mjs`, `[T]viewer-paint-law-26.json`
- Notes: `[T]viewer-tests-2026-11-27.md`, `[T]viewer-actions-2026-11-26.md`, `[T]viewer-26.md`, `[T]viewer-tests-run-2026-11-27.sh`

### WP6: Arrangement and Appearance Browser Coverage, Native Verification Debt

Scope: align, distribute, z-order, group, ungroup, boolean ops, stroke, fill, blend, opacity, fill rule, transform and text or image property edits have native laws but no browser journey. Native verification is blocked: host memory leak (fseventsd), 54 documented harness-debt failures from session 3, editor-tests carve did not reduce the peak.
Files:
- `[E]🎮️commands/🎛️edit-selection/🦀️.rs` and its `🧪️tests/`, `[A]🧬️schema/🧮️geometry/📏️arrangement/`
- `[M]:256-292` (boolean and arrange options), `[M]:130-184` (property field options)
- `[E]📌️panels/🔍️properties/🦀️.rs` and its `🧪️tests/🎛️selection/`
- `[P]🧪️tests/🌐️browser/🟦️.mjs` (new steps), `[H]🧪️tests/🌐️guest/scenarios.json` (hub only covers editor and viewer idle status)
- Notes: `[T]native-green-2026-11-28.md`, `[T]editor-tests-carve-2026-11-28.md`, `[T]host-memory-blocker-2026-11-27.md`, `[T]ts-2026-11-26.md`

## 🔎 Method Notes and Caveats

- Test index: 770 test names found (420 Rust `#[test]`, 350 TS `test()`/`it()`), scanned from `[P]` and `[H]`. File-level reference counts use whole-word or substring matches of the command or utility id, so a few counts are heuristic (for example `pen` and `text`).
- Browser "yes" means the named journey step asserts the feature. Probe-only scripts are not counted as coverage.
- Known statuses are from notes dated 2026-09-05 to 2026-11-28. No build, serve or browser run was made in this audit, so every status is "as last recorded".
- The `[H]` hub composition tests cover only the editor and viewer idle status (`scenarios.json`).
- Ticket folder scratch helpers (`🗑️generated/index-tests.py`, `tests-index.json`, `query-features.py`) are removed after writing this report.

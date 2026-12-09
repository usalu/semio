# Window Selection Audit

A window kind is selection-free when `WindowKindDefinition.interactions` is empty. The six framework interaction verbs (`interactionSelect`, `interactionHover`, `clearSelection`, `selectAll`, `setSelectionMode`, `setInteractionGranularity`) are only injected into apps that declare at least one `InteractionDefinition` (`interaction_action_definitions`). So only apps with an app-level interaction domain can regress.

Method: every `WindowKindDefinition` under `✏️s/🔌️plugins` and `🧰️framework` was scanned (685 definitions). Apps with an interaction domain were compared window by window against the criterion "the window renders entities whose ids are the domain's topology ids, or binds row picks to the domain". Kit helpers (`TableWindowKit::selectable_window_kind`), post-hoc installers (xlsx clipboard and worksheet-pin, pdf page actions, ifc inspector) and builder `window_kind_interactions` calls count as declared. Domains whose picks live in a panel tree (`PanelTreeBuilder::interaction_domain`) do not make the canvas windows selectable.

## Fixed

| Plugin | Window kind | Has selection? | Interactions declared? | Action taken |
| --- | --- | --- | --- | --- |
| mathematical / equation (editor) | `math-graph` (NodeGraph) | yes, node and edge ids are the `equation` topology ids | no | `.window_kind_interactions(..., equation)` in `create_equation_app` |
| mathematical / equation (editor) | `math-geometry` (Canvas2d) | yes, `point-N` ids are the `equation` topology ids | no | same |
| bim / model (viewer) | `bim-view-plan` (Canvas2d) | yes, paints `selected` element ids of `bim.element` | no (the viewer world window was declared, the editor plan was declared) | `.window_kind_interactions(plan::WINDOW_KIND_ID, ELEMENT_DOMAIN)` in `create_bim_viewer` |
| norm, 15 editors (en1990 to en1999, din4108, din16798, din18599, iso16757, vdi3805) | `norm-<variant>-checks` | yes, `render_checks_with` binds row picks to `norm.<variant>` through the controller | no | `selectable_window_definition(crate::VARIANT, ...)` |
| norm, 15 editors | `norm-<variant>-outliner` | yes, `render_outliner_document` binds the tree to `norm.<variant>` | no | same |

New helper: `selectable_window_definition` in `✏️s/🔌️plugins/📕️norm/📇️registry/🧬️contract/🖥️app-surface/🪟️manifest-and-media/🦀️.rs`, next to `viewport_window_definition` and `diagram_window_definition`.

## Checked, already declared

| Plugin | Window kind | Has selection? | Interactions declared? | Action taken |
| --- | --- | --- | --- | --- |
| layout | Blueprint | yes | yes | reference model |
| raster | composite | yes | yes | none |
| forms | blueprint, canvas | yes | yes | none |
| flow, dag, sequence, wires, process3d, generation2d/3d, lowpoly, note, draw, cad, gis, fem, energy, shooting, presentation, writer, puzzle, block, imperative, playbook, vcs, trinity, remodel, architect, sourcing, bim editor, wfc grid/graph, norm viewport and diagrams | main authoring window | yes | yes | none |
| sourcing / curation (viewer) | pool table | yes | yes, through `TableWindowKit::selectable_window_kind` | none |
| stdio xlsx, pdf, ifc | sheet, page, inspector windows | yes | yes, through installers | none |

## Checked, selection-free by design

| Plugin | Window kind | Has selection? | Interactions declared? | Action taken |
| --- | --- | --- | --- | --- |
| layout | Preview | no, read-only | no | none (the case this change is for) |
| raster, note | navigator | no, overview | no | none |
| flow, generation2d/3d | generate form, generations list, generate preview (flow), compiled | no, form and list rows carry no domain id | no | none |
| dag, sequence | compiled | no, derived rendering | no | none |
| sequence, imperative, playbook | script, source | no, text selection is the editor's own | no | none |
| playbook | steps, changes, files, activity | no, scenes pass `domain_id: None` and no selected rows | no | none |
| architect | register, adjacency, report, trace | no, register scene has `selected_id: None, domain_id: None`, adjacency cells cycle a value | no | none |
| lowpoly | UV paint | no | no | none |
| remodel | report | no, read-only table | no | none |
| forms | try, results | no | no | none |
| shooting | icon | no | no | none |
| vcs | editor | no, action panel | no | none |
| energy | structure, zones | no, edit-target leaves, not domain entities | no | none |
| bim | family, family preview | no, follows the selection, does not host it | no | none |
| wfc | bitmap input and output, 2d and 3d previews | no, domain (colour, pin, artifact) is hosted by the panel | no | none |
| space, demonstrator | main table, schema text | no, domain is hosted by the panel tree and the row ids differ from the topology ids | no | none |
| norm viewers | checks | no, rendered without a controller | no | none |
| apps without an interaction domain (all other stdio formats, viewers other than norm, bim, generation3d and sourcing) | any | n/a | n/a | the verbs are never injected, nothing changes |

## Verification

See `browser-e2e.md`, section "Window Selection Follow-ups", for the test runs.

## Compile and Test

Each plugin artifact is its own Cargo workspace: the manifest is the artifact root `Cargo.toml` (the crate's `workspace = "../.."` key points there), not the repo root. Manifests (relative to `✏️s/🔌️plugins`):

- `➗️mathematical/🗿️artifacts/➗️equation/Cargo.toml`, package `semio-s-artifact-mathematical-equation-editor`
- `🏙️bim/🗿️artifacts/🏢️model/Cargo.toml`, package `semio-s-artifact-bim-model-viewer`
- `📕️norm/Cargo.toml`, package `semio-s-plugin-norm-app-surface`
- `📕️norm/🗿️artifacts/<artifact>/Cargo.toml`, package `semio-s-artifact-norm-<variant>-editor` (15 workspaces)

Recipe: native `repo capacity run ... cargo test --manifest-path <manifest> -p <pkg> --lib`, one cargo call per workspace (no workspace is shared). The capacity wrapper sometimes hangs after cargo has finished, so the runner polled the log for `test result` and stopped its own wrapper. Debug live-acceptance tests are slow (en1992 took 1625 s), so after en1992 the remaining editors ran with the filters `window action interaction select touch menu`.

| Crate | Run | Result |
| --- | --- | --- |
| bim viewer | full lib | 11 passed, 0 failed |
| norm app-surface | full lib | 48 passed, 0 failed |
| en1990, en1997, din16798 | full lib | pass (33, 31, 34), 0 failed |
| en1992 | full lib | 25 passed, 1 failed (`live_acceptance::the_retained_handles_of_a_drag_equal_the_resolved_ones_and_follow_the_document`) |
| din18599, en1991 | full lib | 29/31 and 31/33 passed; failed `incremental::*` (unit order, ordered fold, random-edit equivalence) and `live_acceptance::every_registered_entity_kind_deletes_a_multi_selection...` |
| iso16757, en1993, din4108, en1996, en1999, en1998 | filtered | 6, 9, 5, 6, 6, 6 passed, 0 failed |
| vdi3805, en1994 | filtered | 4/5 and 10/11 passed; failed only the `deletes_a_multi_selection...` test |
| en1995 | filtered | 3/6 passed; failed `deletes_a_multi_selection...` and two tests (`a_secondary_click...`, `every_editor_action_is_reachable_by_touch...`) with `kind 'panel': the first row does not resolve: panel.strengthClass.unknown variant ""` |
| equation editor | full lib | does not compile: 61 errors, none in the edited play-app file |

Findings:

- All edited files (equation `🎛️play-app-editor-and-constructor`, bim viewer, `selectable_window_definition`, 30 norm `checks` and `outliner` windows) compile in every crate that builds. No window or selection law failed in any norm editor, the bim viewer or app-surface.
- Every failure is in domain-model or framework code the edits do not touch: incremental-evaluation laws, entity delete cascades (`zone` emits 11 mutations where 2 are expected), the `en1995` panel `strengthClass` default, and the drag-handle law. `incremental_laws!` and the app-surface live-acceptance macro were last modified on Dec 4, before the window edits.
- The equation editor errors come from a framework job and store API migration in flight: `semio_framework_job::close_with_self_funded_context` no longer exists, `ArtifactCommandInputs` gained `snapshot_read`, and `ArtifactStoreOn` and `EquationRetainedCommandWork` lag the new trait. They sit in `📬️store-preparation`, `🛠️retained-command-work-and-job-factory`, the unit tests and the graph window-config mutation. They need the owner of that migration, not this ticket.
- No source fix was needed for the selection change. The six verbs and `window_kind_actions` laws in the framework's `window-selection` test and the bim and norm app-surface tests pass where they compile.

## Equation Editor Port

Status: green. Full lib run t22: 59 passed, 0 failed.

Ported to the current framework API:
- Store preparation: the hand-rolled factory is deleted; the play app uses `store::cold_mutation_apply_preparation_factory` and the cold replay owners (`cold_replay_document_store_owners` with the encoded operation wire).
- Retained command work: `step` takes `snapshot_read`, `close_step` runs through `close_original_granted_step`, checkpoints use `checkpoint_byte`.
- History: the persisted document wire is `artifact_persisted_encoded_binary_operation!(EquationMutation)`, as the norm editors do. This fixed the history-edit laws that failed with "funded final payload extent cannot extend or reallocate" (58/59 at run t14).
- Window config: the graph window owner now declares its original native Pack receiver like the other plugins:
  - `native_pair_demands` and `admit_native_pair`;
  - `OriginalArtifactPackReceiving` for `EquationGraphWindowConfig`, with a `DslReceiving` derive;
  - `NativeReceive` plus `DslOwnedReceiving` on the mutation enum and the `SetCamera` leaf;
  - the operation wire `with_original_binary_receiving()`, which matches its ordinal binary op codec. `with_original_receiving()` expects a JSON operation header and refused the reload with "original JSON operation wire header differs".
- Window-config ownership law: the test asserted an absolute generation of 1. A partition is born with its first mutation, and its generation is the framework's store count (19 here), not a per-window counter. The law now asserts what the window model needs: each window owns a present generation, and two windows that each took one mutation have equal generations, so a shared counter would fail. The TypeScript twin already counts relative increments, so both implementations now state the same law.

## Norm Editor Failures

Scope: the lib tests of the 15 norm editors (`semio-s-artifact-norm-<variant>-editor --lib`). Each editor is its own workspace, so every run built natively with `repo capacity run` at `--memory=3000` (the 4000 MB request starved for about 50 minutes in the shared queue). Later runs built with `--no-run` and executed the test binary directly with `RUST_MIN_STACK=67108864`, as `.cargo/config.toml` sets for cargo.

### Root causes and fixes

| Symptom | Root cause | Fix |
| --- | --- | --- |
| en1995 delete, menu and touch tests: `panel.strengthClass.unknown variant ""` | The `Panel.strengthClass` snapshot schema still carried `widget: reference` from before the field became the `StrengthClass` enum, so the editor seeded `""`. | Snapshot schema now `$ref`s `#/$defs/StrengthClass` with its label. |
| en1995 diaphragm `b_i` grip did not move | `rehome` re-pointed the binding from mm to m but left the 10 mm quantisation step, so nudges rounded to one value. | New `rehome_binding` rescales `Round` and `Choice` quantisation by the home scale; used by `rehome` and `entity_handles`; unit test `a_typed_entity_grip_quantises_in_the_stored_unit_of_its_field`. |
| vdi3805 delete multi-selection | The test copied a row with raw `apply_to_tree`, which skips the derived `catalog.index`, so the fixture was not a canonical document. | The shared live-acceptance macro duplicates through `live_entity_edit` with `DuplicateEntities` and folds it with `step`. |
| din18599 delete: 11 mutations where 2 were expected | Deleting a zone deliberately cascades to its elements. | The assertion expects the sum of the single-delete mutation counts instead of a literal 2. |
| din18599 `unit_ids_are_unique_and_the_global_unit_comes_first` | The first unit was `part:integrity`. | First unit is `global_reading(..)` so its id is `global:document`. |
| en1991 incremental ordered-fold and random-edit laws | NDP reads made outside any check leaked into the next check that drained them, so the explanation text depended on evaluation order. | `discard_ndp_reads` between the check blocks of the en1991 inferences. |
| en1992 drag-handle law, en1990 marker law | Timing flake: `paint_report` can return a partial report after the 16 ms budget. Both passed alone. | Shared macro `settle(doc)` waits for `NormFamily::live_report` before each probe. |
| en1993 `compiled_input_metadata`, `history_edit_inputs_resolve`, `history_edits_end_to_end` | `change-fatigue-category` and `change-bridge-category` declared `widget: text` on an integer. | Both mutation schemas use `stepper`, step 1, precision 0. |
| en1993 asset laws (`round_trips_byte_identically`, `regen_dsl_and_pack`) | The bundled DSL assets predate the codec (`kind:ENUM`, `reliability-class`). | Assets regenerated with `SEMIO_UPDATE_GOLDEN=1`; `steel-showcase` DSL regenerated from `full_showcase()` (it lacked `plate-ic`). |
| en1993 pane-tree law | Mobile and tablet reach the outliner as a tab (`MOBILE_ROLES`, `focus_order`), the test still listed four windows. | Test lists five windows for mobile and tablet. |
| en1993 accessible-name law | The shared check row speaks `Info` as not applicable, the test only exempted `NotApplicable`. | Test exempts `Info` as well. |
| en1993 handle-write law | Test wrote `1.0` to every field, now rejected for integer and token fields; the mutation enum is grouped so `Debug` starts with the group name. | Test writes an integer or the first token by quantisation and reads the leaf variant. |
| en1993 German scene leak | Mode siblings of members and frame bars named the German entity `"<English label>: <mode>"`, and the sway force used the English id `design` without a German word. | `push_mode` takes the English and German member names; the sway force reads `Schiefstellungskraft für Knoten`. |
| en1993 fold versus full evaluation | The full run emitted later passes (plastic analysis, ductility gate, annex blocks) under the `members`, `siloShells`, `platedPanels`, `bridgeFatigue` and `coldFormedMembers` tags, so one unit held checks that the full run emits far apart; unit order did not follow the code order; an early `en1993.empty` return skipped rows the units still ran; NDP reads leaked across rows. | Own tags `plasticAnalysis`, `ductilityGate`, `annexSiloShells`, `annexPlatedPanels`, `annexBridgeFatigue`, `annexColdFormed`; units listed in code order; `subject_is_empty` shared by the checks and the units; `Scope::admits` discards the NDP reads of the previous row, `Scope::includes` is the pure test. |
| Diagnostics | `every_unit_declares_all_it_reads` stopped at the first unit; scene violations named only an index. | The law collects every unit with its undeclared collections; `assert_scene_laws` prints the entity id. Both laws are as strict as before. |
| en1990 / en1991 window and arena tests | Tests built documents with ids absent from the arena fixtures, and read text with a key the fixture did not carry. | Arena fixtures carry the ids the tests use; `keyed_text` reads by key. |
| en1995 strength class, incremental laws | Strength classes were upper-case in the fixture while the schema enum is lower-case; NDP reads leaked between checks like en1991. | Lower-case strength classes; `discard_ndp_reads` between check blocks. |
| iso16757 row replacement | `row_leaf` replaced a row through a path that did not exist for the handcrafted rows. | `row_leaf` replacement addresses the row by its id. |
| en1994 `wave3` tests | Two tests used `structureKind: "wave3"`, which the schema does not know. | They use `"bridge"`. |
| en1994 stale showcase asset | Stud x positions of beam B6 and the case rows `case-c94-13..18` of `composite-showcase` no longer matched the fixture. | The DSL is regenerated from `🧪️tests/🧫️fixtures/🎪️showcase/🔣️.json`. |
| en1994 retained fold versus full run | NDP reads made outside a check leaked into the next drain; fire checks used the label as subject entity, the retained units use the beam id. | `discard_ndp_reads()` at the start of `evaluate_scoped` and before every beam, column, slab, fire, bridge and cases block; `ins_ref` and `fire_rem` use `beam.id`. |
| en1994 remedy law | Remedies that did not lower utilisation: heavier HEB options that did not dominate the current section; spacing moves that did not help; a stud fatigue remedy on the wrong lever; an insert at midspan with equal halves. | `SteelSection::heavier_options` (catalogue HEBs strictly dominating on area, w_pl_y, i_y and a_v); `spacing_move_helps(..)` guards spacing and detailing remedies; delta-sigma and stud-fatigue remedies are action-based (`deltaTauKPa`) or change the stud diameter or `steel.iYM4`; `next_position_m` returns `mid_m()` when both halves are equally strong. |
| en1993 remedy law (62 findings) | Remedies offered section ids the document does not contain, remedies that did not lower utilisation, a remedy on a check that vanishes. | `fire_summary_of` and `fire_remedy` pick the lever; the fatigue spectrum remedy has its subject path; the flange-induced remedy is `cap(... afc/(u*u))`; the tower force-coefficient remedy is conditional; `base_normal_remedy(j, fc)` only when the bearing check fails; `GoverningPlane` remedies; `mat-1-4301` renamed; IC frame handedness fixed; `jointPlates` reads declared. |
| en1993 diagram laws (25 findings) | German titles read as English because they carried the free-text member label; unbound markers had no `reference:` id; a NaN column in the plastic-force table; unordered bolt-layout axis domains. | Titles use `member.id`; unbound markers are `reference:marker-{axis}`, `reference:marker-ltb`, `reference:marker-spacing`; the plastic-force column is chained only when `view.plastic` is Some; the bolt-layout domains are guarded with `.max(1.0)` and `.max(1.0e-3)`. |
| Parallel-only failures (compliance, en1994) | `live_report!` kept one process-global session per family behind a global `OnceLock` with one global cancel; concurrent tests (and, in the product, concurrent windows and instances) displaced each other's document, cancelled each other's commits and held the session mutex across a whole evaluation. A `report_for` document swap also left stale units. | See "Session root cause" below. |

### Session root cause and fix

1. Process-global session plus unlocked global cancel: a `cancel_live` of one request truncated the commit report of another. Fix: every `commit` and `report_for` takes a caller-owned `CancelToken` (`plan.token`); the shared handle (`cancel_handle()`, lock-free) is only the live-lane cancel and never reaches a commit. A law proves that cancelling the caller's own token stops the call and that a concurrent `cancel_live` does not truncate it.
2. Stale-unit hole: swapping the document inside `report_for` left units evaluated for the old document. Fix: `EvaluationSession.foreign_baseline` is set by `mark_foreign_baseline()`; only then does `update` sweep and rehash all units (cheap commits stay cheap). The law keeps the narrow `ChangedSet::at(["members.1.load"])`.
3. Lock held across a whole evaluation: `SharedEvaluation(Mutex<EvaluationSession>, Mutex<Option<Stepping>>, CancelHandle)` with `holds()`, `is_idle()`; `SessionPool<S>` (`MAX_SIBLINGS = 7`, `lease`, `session_for`, `recent`, `cancel_all`, `primary`) and the `Lease<S>` guard: a slow evaluation of document A no longer delays the report for document B.
4. `live_report!` is now `pool()`-based: `report(doc)` = `report_with(doc, &CancelToken::never())`, `spawn` and `responsive` use `session_for`, `report_now`, `settled` and `progress` use `recent()`, `cancel` = `pool().cancel_all()`.
5. Remaining defect, not fixed here (the sweep): the pool is keyed by document equality, not by owner. Two windows on the same instance (or the paint of one window after another window's evaluation) still compete for the primary session and the 16 ms paint budget then returns a partial report that the checks window presents as final. This is why en1994 `render_right_after_an_edit_shows_updated_checks_without_evaluate` fails only under parallel execution; alone it passes.

### Sweep inventory (window-owned live sessions, settled/pending report)

Decision: the owner key is the framework window id, not the instance id (two windows on one instance must not share a session).

Request context to thread (name suggestion): `LiveRequest { owner: WindowId (&str), token: CancelToken }`.

Hook signatures to change (all under `✏️s/🔌️plugins/📕️norm/📇️registry/🧬️contract/🖥️app-surface/`):

| File | Items |
| --- | --- |
| `🫧️live-lanes/🎛️editor-wiring/🦀️.rs` trait `NormLiveEditor` | `live_handles(document, selection)` (l. 222), `live_entities(document)` (223), `live_scene(document, view)` (226), `live_diagrams(document)` (229, default method) |
| same file, macro `norm_live_editor!` (l. 703) | impls at l. 724, 728, 740, 745; they call `paint_report::<Family>(document)` |
| same file, free fns | `paint_report` (396), `settled_report` (402), `paint_report_of` (405), `live_context_menu` (414), callers at 481, 504, 532, 549, 560, 694; scene callers at 255, 505, 533, 543, 563; handles and entities callers at 275, 306, 307, 359, 462 |
| `👁️viewer-surface/🦀️.rs` trait `NormViewerSurface` | `view_report(document)` (26), `view_scene(document, report, view)` (27), `view_diagrams(document, report, focus)` (28); macro `norm_viewer_surface!` (313) impls at 323, 327, 331; callers at 44, 45, 83, 85, 87, 113, 139, 142 |
| `⌨️command-args-and-dispatch/🦀️.rs` (334), `🪟️manifest-and-media/🦀️.rs` (288), `✏️edit-rules/🎮️commands/🦀️.rs` (207) | callers of `Fam::live_report(document)` |
| `🧪️tests/🔬️live-acceptance/🦀️.rs`, `🧪️tests/⏱️latency-bench/🦀️.rs`, `👁️viewer-surface/🧪️tests/🦀️.rs` | callers of `live_handles`, `live_entities`, `live_scene`, `live_diagrams` (about 20 sites) |

`NormFamily` (`⚖️compliance/🏛️norm-error-and-family/🦀️.rs`, l. 98): `live_report(document)` becomes `live_report(document, request: &LiveRequest)`; `live_responsive(document, budget)` (l. 102, default delegates to `live_report`), `live_progress()` and `cancel_live()` take the owner too. Callers in the same file: l. 145, 174, 179, 185 (the `Evaluated` holder). There are 31 `NormFamily for` impls (15 editor families, the viewer families and the test families; `grep -rn "NormFamily for"`), each forwarding to its `live::report`, `live::responsive`, `live::cancel`; 78 files mention `paint_report_of`, `live::responsive` or `live::report` (editor `🦀️.rs`, viewer `🦀️.rs` and the viewer `📈️diagrams` and `🧊️viewport` windows of every artifact; en1995 and en1999 and en1998 call `live::responsive` directly from the viewer).

`live_report!` macro (`⚖️compliance/⚡️incremental-evaluation/🛰️live/🦀️.rs`, l. 27): `report`, `report_with`, `spawn`, `responsive`, `report_now`, `settled`, `progress`, `cancel` all gain the owner. Delete `report(document)` once no caller needs the never-cancelled report (tests and exports then pass `LiveRequest::detached()`). `SessionPool::session_for` becomes `session_of(owner, document)`: a map owner -> `SharedEvaluation` with the same `MAX_SIBLINGS` bound, evicting the least recent idle owner; `cancel_all` becomes `cancel(owner)`; the window close must drop its entry (see `HostEvent::Retiring { window_id }` in `🔌️plugin/📜️declaration/📨️emission/🦀️.rs`).

Where the window id is available in `semio_plugin` (framework, under `🧰️framework/🛍️products/💻️os/🔨️modules/`):

| Site | Form |
| --- | --- |
| `🔌️plugin/📜️declaration/👁️view/...` `ViewModel` (`🧰️framework/🔨️modules/🛂️manifest/🖼️view-model/🦀️.rs:24`) | `view.window_id: Option<String>` (`TreeWindows::for_body` already reads it); this is the one every `render_norm_viewer` and editor `render` receives as `view: &ViewModel` together with `body_key` |
| `🔌️plugin/🪟️window/🦀️.rs:265` | `PreparedScenePages::window_id()` |
| `🔌️plugin/⚛️reactor/🪟️surfaces/🦀️.rs:35` | `SurfaceRole::window_id() -> Option<&str>` |
| `🔌️plugin/🌱️initialization/🌱️genesis/🦀️.rs:147` | `window_id()` of the genesis sources (empty when none) |
| `🌊️flow/🖥️host/📤️publication/📡️invocation/🦀️.rs:51` and `🧾️request-work/🦀️.rs:14` | `window_id()` of an invocation and of request work |
| `🔌️plugin/🪟️window/🎚️config/.../📐️owner-contract-and-mutation/🦀️.rs:107, 175` and `🪟️window/🫧️transient/🦀️.rs:116, 153` | per-window config and transient owner ids |
| `🔌️plugin/📜️declaration/📨️emission/🦀️.rs:937` | `HostEvent::window_id()` (blur, retire, base moved) |

Commands and lane events (`live_lane`, `lane_events`) reach `NormLiveEditor` without a `ViewModel`: the window of an invocation must be added to `LiveInvocation` (or read from the invocation context above). Instance-scoped paths with no window (history, `evaluate_units`, tools) use an owner derived from the instance id and a reserved `instance:` prefix.

Settled/pending report design:

- Paint returns `(report, settled)`; today `paint_report` throws the flag away (`paint_report_of` returns `.0`). Introduce `PaintedReport { report: Arc<CheckReport>, settled: bool, progress: EvalProgress }`.
- The checks window, the viewport check overlay and the diagrams window show pending checks (a "settling" status row with the determinate progress bar of `EvalProgress`) and never present a partial report as the final result; counts and the worst-utilisation bar are labelled as preliminary until `settled`.
- When the budget (`PAINT_BUDGET`, 16 ms) runs out the owner's `Worker` keeps evaluating; on settle it emits a repaint request for that window (the lane clock already has a refresh pending flag, `mounted_ui_refresh_pending`).
- Laws to add: (1) a paint right after an edit returns `settled == false` with progress, never a partial report flagged as settled; (2) after the worker finishes, the next paint is `settled == true` and equals the full evaluation; (3) two owners on the same document do not displace each other (the failing parallel en1994 test); (4) a slow evaluation for owner A does not delay owner B beyond a small bound; (5) closing a window drops its session; (6) `cancel(owner)` cancels only that owner.
- Remove `settle(doc)` from the shared live-acceptance macro once the laws above make the settled state explicit.

### Latency benches

Source: `🧪️tests/⏱️latency-bench/🦀️.rs` (app-surface). The gates (`assert!(!report.release || failures.is_empty(), ..)`, l. 368) are enforced in release builds only; a debug run measures, prints the `[latency]` lines and passes whatever the numbers. The `release_only` bench is ignored in debug for editors whose unoptimised projection takes hours.

en1993, debug build (not enforced; machine saturated by other agents' builds, so only an upper bound):

| Gate | p50 ms | p95 ms | Budget ms |
| --- | --- | --- | --- |
| cold-drag | 235.5 | 235.5 | 1000 |
| cold-evaluation | 54.9 | 54.9 | 1000 |
| drag | 327.1 | 578.9 | 12 |
| commit | 25.7 | 37.6 | 400 |
| touch-drag | 344.1 | 431.9 | 24 |
| touch-nudge | 349.3 | 581.4 | 400 |

en1993, release build (own target dir, deleted afterwards; machine still loaded by other agents):

| Gate | p50 ms | p95 ms | Budget ms | Verdict |
| --- | --- | --- | --- | --- |
| cold-drag | 30.6 | 30.6 | 1000 | ok |
| cold-evaluation | 13.0 | 13.0 | 1000 | ok |
| drag | 32.0 | 63.4 | 12 | FAIL |
| commit | 5.6 | 47.8 | 400 | ok |
| touch-drag | 28.2 | 37.2 | 24 | FAIL |
| touch-nudge | 33.2 | 39.3 | 400 | ok |

Finding: the release gate for en1993 FAILS (`latency-bench/🦀️.rs:368`, drag p95 and touch-drag p95 over budget, 10.5 s run). I did not change the gate policy. Not attributed: there is no pre-session baseline, and the run was on a loaded machine. Leads for the owner: every drag tick calls `live_scene` -> `paint_report` -> `live::responsive` -> `pool().session_for(document, ..)`, which compares the document against pooled sessions by equality (a full document comparison per tick) and may wait on the primary session's mutex; the per-window owner key of the sweep (owner lookup instead of document equality) removes that comparison. The en1994 bench was not run (the debug binary would not be enforced and the release build of en1994 was not built).


### Status per crate

| Crate | Last full lib run | Note |
| --- | --- | --- |
| din18599 | 31 passed, 0 failed | |
| en1992 | 26 passed, 0 failed, 1 ignored | |
| en1997 | 31 passed, 0 failed, 1 ignored | |
| din16798 | 34 passed, 0 failed | |
| vdi3805 | 35 passed, 0 failed | |
| din4108 | 36 passed, 0 failed | |
| en1996 | 35 passed, 0 failed, 1 ignored | |
| en1999 | 34 passed, 0 failed, 1 ignored | |
| en1998 | 38 passed, 0 failed, 1 ignored | |
| en1995 | 40 passed, 0 failed | |
| en1991 | 40 passed, 0 failed | before the final shared session edits; see the compile checks |
| en1990 | 39 passed, 0 failed, 1 ignored | before the final shared session edits; see the compile checks |
| iso16757 | 38 passed, 0 failed | before the final shared session edits |
| en1993 | 80 passed, 0 failed (run X) | before the pool and paint-lane changes; rebuilt since (lib tests compile with the `incremental_laws!` `CancelToken` import) and the latency bench ran; the full suite was not rerun |
| en1994 | 57 passed, 2 failed (run G); after the stud, delta-sigma and shear remedy fixes the remedy law passes alone (1 passed, 1231 s) | the one remaining failure is `render_right_after_an_edit_shows_updated_checks_without_evaluate`, parallel only (shared primary session, needs the sweep); the full suite was not rerun after the remedy fixes |
| compliance (`semio-s-plugin-norm-compliance`) | 34 passed, 0 failed (laws: concurrent cancel, narrow ChangedSet, no lock across evaluations, paint-lane/pool) | |

Compile checks: `cargo check --tests --workspace` over all 16 norm artifact workspaces through `repo capacity run`: see the list below the table (filled in when finished).

en1994 remedy fixes of this round (all in `🧮️compliance`): delta-sigma fatigue offers heavier catalogue sections as a `steel.designation` choice (the `steel.iYM4` write was overridden by `SteelSection::resolve`); vertical shear offers the area-load remedy only when V_Ed exceeds V_pl and the web-thickness remedy only for non-catalogue sections; stud fatigue offers one joint remedy: one peer remedy per stud below the searched diameter X (`required = d_min * sqrt(dtau/limit) * 1.001`), all carrying the same `options` path list, so applying one raises every governing stud together (an action-based fatigue stress range keeps its single remedy). The 64-edit bound is the single constant `semio_s_plugin_norm_compliance::MAX_REMEDY_WRITES` next to `Remedy::options` (it replaces `NORM_LIVE_MAX_WRITES`); more than 64 studs below X yields no remedy.

Clean long-term fix, schema-first: a per-beam stud diameter lever (one field on the composite beam that the stud rows default to), so the remedy is a single-field edit instead of a joint plan over rows.


### Open

- en1993 release latency gate fails (drag p95 63.4 ms vs 12, touch-drag p95 37.2 ms vs 24); not attributed, see Latency benches. The gate policy is unchanged.
- A per-beam stud diameter lever (schema-first) would replace the joint stud remedy.
- en1994 `render_right_after_an_edit_shows_updated_checks_without_evaluate` fails only in parallel until the sweep lands.

- The sweep above (owner key, `LiveRequest`, settled/pending presentation) is not done; a fresh agent takes it.
- The framework history and dispatch tests of the norm editors are extremely slow (a single en1993 history test took 54 minutes in a saturated run). The profile points to JSON pack parsing and retained-clone stepping in the publication pump (`🔌️plugin/🧵️instance/🧾️typed-operations/📥️staging/📬️publication/🏃️mounted-run-and-pump` and `🏪️store/⚙️engine/🧳️bundle`), another agent's area with `[stallprobe]` debug probes; not norm code.

## Window-Owned Live Sessions

Status at 2026-12-08 08:20: implemented, partially verified, blocked by an external deletion of the norm tree.

Implemented: owner-keyed `SessionPool` (16 owners, LRU idle eviction, `retire`), `LiveRequest { owner, token }` threaded through `live_report!`, `NormFamily`, `NormHost`, the editor and viewer app surface, 15 editors, 15 viewers and their tests; the never-cancel `live::report(document)` is deleted; `PaintedReport` carries settled/pending and `ChecksPending` renders the pending row. New laws: two windows on different documents keep their retained evaluation; a budget-exhausted paint is pending and the follow-up repaint settles; cancelling one window never reaches another.

Verified: `cargo check` of compliance, app-surface and edit-rules is clean; `cargo check --workspace --tests` of the norm root is clean. Artifact workspaces: en1990, din18599, en1997, din16798 had remaining call-site errors (viewer viewport tests and the `incremental_laws!` macro, both fixed afterwards but not re-checked); the other artifact checks did not run.

Blocked: from about 08:05 the norm tree (compliance, registry, most artifact sources, Cargo.toml files) was deleted from the shared worktree by a process outside this task. Compiling, the en1993/en1994 suites and the release latency bench (drag p95 63.4 ms against 12 ms, touch-drag 37.2 ms against 24 ms) could not run. No latency fix was made.

Open: re-establish the norm tree, re-run `cargo check --tests` per artifact, run the en1993/en1994 suites in parallel, profile the drag path in release (suspects: per-tick document equality in the `committed_scene`, `gesture_handles` and `overlay_preview` memos, and `commit_background(.., ChangedSet::all())` per tick); command-lane paths use owner `instance:main`; the standalone viewport and diagram windows show no pending row; `settle` is still in the live-acceptance macro.

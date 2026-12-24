# ⚡️ Robustness and speed fixes of the live CAD Rust code (2026-12-24)

Short names as in `brief.md`; `E` = `ANY/✏️editor`, `G` = `ANY/🚪️io/🗺️geometry-import`, `I` = `E/⚙️engine/🕹️interaction`. Input: `audit-robustness-speed.md`.

**Nothing was compiled or run.** All claims are from reading. Other agents edited the same files during the work (kit, engagement commands, edit mode, interaction engine); the compile run is the first real check.

## The two open questions (read in the framework)

- **A transient change re-renders.** `Emit::default()` carries `UiDirtyScope::Full` (`plugin/📜️declaration/📨️emission`), and the publication step pushes the emit's scope to the UI outbox. So every pointer move repainted every window body and panel.
- **The revision lookup fails only when the pane has no live child store** (or the fixed child root is full). The content then is the bundled genesis, so "no revision" is a valid cache key.
- A child's content revision covers artifact id, genesis digest and the whole applied and redo history (`store/📒️ledger`). Undo, redo and remote edits give a new key.

## Findings

| # | Status | What changed |
|---|--------|--------------|
| 1 | fixed | Panes are composed once per (document id, child id, model revision, brep revisions): `G/🗄️pane-cache` (new), LRU 12, thread local. `CadComposedPanes` holds `Arc`s. An unchanged brep keeps its tessellation across recompositions. Bound breps are found through a set. The static scene lanes (meshes, instances, fit, pick targets) are cached per composed pane, selection, hover and language (`E/🎭️modes/✏️edit`, LRU 8); others have since added layers, isolation and result-consumed ids to that key (I added the last one). |
| 2 | fixed | The window transient has a new field `engagementPointerJson` (context entries changed since the session was written whole). A pointer move writes only that; the session text is decoded once per distinct value (LRU 8). Files: `E/🧰️kit`, window-transient Rust, JSON schema, TS twin, fixture, unit test. A pointer move now repaints only the session's view and the engagements (`UiDirtyScope::Partial`), and nothing when nothing changed. |
| 3 | fixed | A live child of the wrong dialect or type is a `CadPaneFault`: the pane is empty, not genesis; its window shows the bilingual notice `cad.pane.unreadable`; commands that write a child or export are refused (`cad_admit_emit` at both dispatch sites; another agent extended it to the staged export). The gate is document-wide, not per pane, because linked edits and exports span panes. |
| 4 | fixed | Mesh roster rows are cached per object (`MeshRow`: field digest, owned mesh identity, edited-topology stamp). One edited object is one tessellation. Primitive objects share one geometry import (`CadHostImport`). The old lane key ignored owned-mesh and topology changes, so it could serve a stale mesh; that is fixed. |
| 5 | fixed | The six `expect`s in the picked-import job are typed job faults. |
| 6 | partly | `cad_commit_scene` is built once per composed pane and returns `Arc`; `cad_pane_models` is cloned once per revision and returns `Arc`; `CommitScene::object` is indexed; copy commits decode each pane once; transform yields use an id set. **Left:** `CadPaneModels::pane_of` is still a linear scan (its tuple shape is built by tests and by others' code). |
| 7 | fixed | Mirror and shear read the raw geometry's handles once per commit. |
| 8 | partly | DWG entities are bucketed by layer in one pass. **Not done:** sliced OBJ/mesh/DWG import with progress and cancel, and the OBJ text round trip per imported mesh. These converters are synchronous framework-signature functions; slicing them is its own job-framework change. |
| 9 | **not done** | The commit on click still runs in one step. It needs the engagement tools to become staged retained work with a progress and cancel contract (as the export now is). Another agent's result-preview hop covers preview computation, not the commit. |
| 10 | fixed | Items too long for the 1 m grid go into a 16 m grid; only items longer than that are walked by every query. |
| 11 | fixed | The scene index key is the pane revision key (no error path), plus construction plane and hidden layers. `cad_snap_scene` (hidden layers do not snap) was left unused and ill-typed, most likely by my replacement of the attach block landing next to the layers change; I rewired it. **Please check this spot.** |
| 12 | partly | The per-render contributions parse is deleted (its result was unused). **Left:** the second `pointer_axis` evaluation and one `DefinitionPass` per guard: microseconds, in a file under active change. |
| 13 | fixed | A host with zero plan length is not indexed. |
| 14 | fixed | A transition calling an unknown interaction is refused before any effect; a test checks every spec's call names. |
| 15 | fixed | At most 32 suspended callers; a call beyond is refused before any effect. |
| 16 | test only | Not reachable from input; a test now checks every import format has its table row. `unreachable!` stays, as returning an error would change three `&'static` accessors for a static-table invariant. |

## Tests added (none run)

`E/🧪️tests/🔬️unit/🧠️caches-and-faults` (mounted in the `commands-engagement` suite), with fixture `🚨️pane-read`: composed once per revision; an edit recomposes only its pane; 1,000 objects with pointer moves rebuild no lane and no mesh, one edit tessellates one mesh; a move decodes and encodes no session and repaints one view; unreadable child is a fault, absent child is genesis; long walls elsewhere are not examined by a snap; format table. Plus the call-name test in the interaction unit tests. `engagement-and-import` now asserts the pointer field changes.

## Untested and open

- Compilation and all tests.
- No test drives a real unreadable child through a mounted app (no fixture can build one), so the refusal gate and the window notice have no test.
- The new tests have no third-party cross-check; they are count and identity laws.
- "A pointer move recomputes only the overlay" holds for composition, lanes and meshes. The cached lane strings are still copied into the scene each render, the selection lane and preview are rebuilt, and the revision key hashes every brep child's revision (linear, cheap).
- Caches are thread local. In the guest that is one instance; on a multi-threaded native host each thread warms its own.
- The 1,000-object test ignores the surface assembly result, because the carrier capacity for that roster size is unknown to me. Whether the real app can carry a 1,000-mesh roster is worth checking.

## Second pass (coordinator follow-up; this supersedes the rows above for 6, 8, 9, 12, 16)

Still nothing compiled or run.

- **9, commit on click: already staged, nothing added.** Since the first pass, commits of kernel edits go through `interaction::result::settle`: the finished preview is taken when its key (scene revision, tool, evaluated parameters) matches, otherwise the same `EditJob` runs in slices over `previewResult` hops with its progress shown, and `engagementAbort` calls `forget`, which drops the job. **Still synchronous:** tools whose `EditRequest` is one `Tool` kernel call (shell, offset, draft, revolve, pipe, …; the modelling-tools agent `ae5ce172eee5feac9` is adding `begin`/`finish` halves inside `EditJob`, agreed by message), constructions and transforms (no staged kernel operation exists for them), and sessions no window shows (agents). There is no explicit test of mine for the reuse.
- **8, picked mesh and DWG import: staged.** `CadObjectImport` (`io/📥️import-objects`) reads the file in one turn and converts one mesh, node or STEP solid per turn (`plan_cad_import_objects` in `🛡️import-admission`); `📂️picked-import-job` drives it with stages `cad-import-decode`, `cad-import-convert`, `cad-import-place` and stops on cancel. `decode_cad_import_objects` is unchanged for its other callers. Coordinated with the io agent `acbf8c7c606b92e0a` (it left this to me). **Limits:** the file read itself is one turn; STL, a single-part OBJ and an over-512-part file are one kernel call; the job has stage names but no numeric progress; the inline `importCadFile` command (scripts and agents) and media import are still one step. The format-to-kind mapping now exists both in the planner and in the leaf deserializers.
- **6:** `CadPaneModels::owners()` indexes the move and copy commits. Delete and duplicate still scan once per selected id.
- **12:** the drag axis is evaluated once per event; a transition choice shares one `DefinitionPass`.
- **16:** `row()` returns `Option`; no `unreachable!` left, a missing row offers no kind or extension.
- **Unreadable child:** new test `an_unreadable_child_shows_the_notice_and_blocks_edits` builds a child view with a readable Shape model and a Building child that holds a string, then checks the fault, the window notice and the refused `addObject` in the readable pane. It leaks the two view roots and the lease registry on purpose (their retirement needs a funded caller).

## Cache coverage of the state added since (read, not run)

| State | Covered by |
|---|---|
| layers | scene-lane key holds the whole layer list; scene-index key holds hidden layer ids |
| object colour and material | part of the model child (revision) or of the layer list |
| annotations | drawn per render, not cached |
| active plane | scene-index key; preview and selection lane per render |
| display mode, section, pick filter | written per render (selection lane and modelling options), not cached |
| isolate | scene-lane key |
| result preview (faded consumed objects) | scene-lane key |

Not covered by any test: a layer, isolate or plane change invalidating its cache.

**Update on 9:** the modelling-tools agent reports that shell, offset, draft, revolve and pipe now run as staged `EditJob` work (`solid_tools::begin`/`proceed`, `Work::Tool`, `advance`); this supersedes the single-call note above for those five. I only checked that the names appear in `🧮️edits`; nothing is compiled.

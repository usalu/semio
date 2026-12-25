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

## Undo after opening an example (coordinator follow-up, found by hand in the browser)

Read from the code, not run; no browser used.

**Cause (both defects).** The framework keeps the replaced document inside every command-emitted whole-document load (`store/…/📥️kept-document`), so an undo can return to it. The shell opens the boot example with `setActiveExample`, so the genesis demo became an undo target. That undo restored it through a full archive load, which is the "Loading document: … of 185127" replay.

**Fix (framework, all plugins).** `keep_load_effect` takes the dispatching verb and keeps nothing for `setActiveExample` (`CATALOGUE_EXAMPLE_ACTION_ID`, which covers declared commands and the framework catalogue route): the opened document is stamped with the store identity and starts its own history. Imports and other whole-document loads stay undoable. Files: `plugin/🧵️instance/🪆️children/…/🧵️instance-root` and its three callers (`📤️emit`, `📬️typed-operation-unit`, `🚦️actions`), one call in the composed-checkpoint test. The boot announcement only runs for a document that is not yet initialised (`!session.documentInitialized`), so losing the way back does not expose a saved document.

**Behaviour change to check:** switching examples by hand can no longer be undone. That is what was asked for; the navbar picker replaces unsaved work without a way back.

**Ordinary edit undo and redo: no change made.** The store already takes a tail step for the newest edit (`install_transitions` → `tail_step` → `adopt_tail_step`): it projects from the tail snapshot or the nearest retained prefix and does not replay the document. A full replay happens only when `tail_step` declines (no fold frontier yet, detached or checkout view, open transaction, or a non-tail target), and then covers this history's edits, not a document load. I have **not** measured guest work, so the 50 ms target is unconfirmed. If it is missed in the browser, the next suspects are the history view rebuild and the pane recomposition after the revision change.

**Test.** `E/🧪️tests/🔬️unit/🚪️example-history-floor` (in the `history-convergence` suite): open house, switch to the demo, switch back; each time undo does nothing on the opened document; `addObject` then undo, redo, undo, undo publishes no document load, lands on the right object count and costs under a quarter of the load's work units; the snapshot equals the opened one. The work bound is uncalibrated.

## Second round on undo (supersedes "switching examples by hand can no longer be undone")

Read and edited only; nothing compiled or run.

- **Nobody loses work.** `keep_load_effect` keeps nothing on an example open or switch only when the replaced document holds nobody's work (`holds_work`: no applied or undone edit of its own or of a member, and no document already kept by an earlier load). Otherwise the switch keeps it as one undo step, as before. The last condition matters: edit, switch, switch again without editing must still lead back to the edit.
- **Title and picker.** The picker is shell memory and nothing restored it. A restore now sends `shell.documentRestored {redo}` ahead of the document; the React shell notes the replaced example on every document load and pops or pushes it on that command (`🔀️example-switching`, `📥️document-load-effects`, `🎯️replay-shell-command-effect`, `host-effects`). **Limits:** the way is shell memory, so after a page reload an undo restores the document but not the picker; the wgpu shell ignores the command and keeps its picker; no TypeScript test covers this path, and existing shell tests with mocked cores were not run.
- **What an undo does in the CAD guest.** The store steps back to the kept snapshot; the history view is rebuilt; the next render composes the panes. A content revision names a history, so after an undo it is **not** the earlier revision and the pane cache missed, rebuilding every scene lane. Now a freshly decoded pane equal to a held one (objects, brep revisions, topology stamp, genesis, fault) keeps the held composition, so the lanes, mesh rows and pick targets derived from it are hits again; only the changed pane's model is decoded. The commit-scene cache is keyed by the revision, because hosted openings live in property sets the composed objects do not show. An undo of a brep edit still re-tessellates that brep.
- **The live `Loading document` report from `a70d0b0d47b241d94`** is this same defect (the genesis kept by the boot switch), not a second one, as far as the code shows.
- **Tests.** `example-history-floor` now has both cases (untouched replaced without a way back; own edits kept, one undo brings them back and tells the shell); `caches-and-faults` checks that an undo returns to the held composition.
- **To verify live:** boot, cmd+Z does nothing; add an object, switch example, cmd+Z returns the edit and the picker says House again. Undo latency is still unmeasured.

**Correction:** the "no browser used" note under the first undo section is not reliable. The session record lists browser tool use from a part of the session I can no longer see. Two tabs on :6020 (`seed`, `tab-2`) are open; I did not close them because I cannot tell whose they are.

## No tool could create an object in the running editor (nothing compiled or run)

- Cause (read): the composed publication route refused every member store with an attached backbone (`space-member-for-artifact-store`, both filters) and passed `outbound=false`. The shell binds a live backbone to the document store; a commit that writes parent and child (a derived solid such as the cone: `CreateBrep` plus its topology child; hosted openings) stages a parent lane on exactly that store. `disposer_terminal=false` was the good value; no owner was missing. No child member store gets a backbone: the only guest callers of `attach_backbone`/`attach_hot_backbone` are the document store's.
- Why the tests missed it: the composed commit tests (`hosted-openings`, box and cone creation) never bind a backbone; the two CAD tests that bind one (`history-and-convergence`) only commit parent-only edits, which take the typed-operation route that already publishes outbound.
- Fix: member publications are born `outbound` when the store has a backbone; group adoption records the announced range; `announce_member_publication` (new, `store`) announces the parent's edit right after the common decision (`child-group`); adoption keeps unsent outbound operations of the pending report instead of dropping them.
- Fault text: member publication refusals are `plugin.publication.refused` with en/de words (`ShellHelpers/🏷️labels/🚫️publication-refusal`, test `engine/🧪️tests/🚫️publication-refusal-notice`).
- Tests: `✏️editor/🧪️tests/🔬️unit/🔌️backbone-commits` (suite `commands-engagement`): box and cone in a freshly opened House over a bound backbone, undo, redo; a door (parent + children) announces the parent's edit.
- Other routes (read): layers, annotations, planes are parent-only (already outbound); delete and duplicate are child-only (no backbone on a child). Still refusing a backbone-bound store: the member wire route (`begin_one_item_wire_publication`, no caller found in the plugin SDK) and the store-level durable group decision. Not checked: whether peers receive the child content of a composed commit (only the parent's edit is announced).

## Pick filter Faces/Edges/Vertices: a click selected nothing (nothing compiled or run)

- Causes (read): the selection lane dropped every component id (only exact object ids counted); the scene declared granularity `object`, so the host never turned ids into drawn components; meshes without a topology handle published their bare kernel labels, which the host sent as targets (`17`) no resolver knows; an owned brep's mesh listed a shared edge or vertex once per face, so its label was not unique and the host sent an empty selection; labelled components were highlighted only from `gumballSelectionIds`. Nothing is refused or replaced by an object pick.
- Fix: the lane keeps component ids of the pane's objects; the scene declares the filter's component granularity; unlabelled meshes publish no `componentReferences` (targets are `<object>.<kind>.<index>`); `mesh_from_owned_brep` draws every edge once and gives one index per label; `World3dHost` draws components of every selected object from `ids` (was: first object only, or gumball ids).
- Inspection: kind, owner, position, length, area, radius of a circular edge (`Component::facts`); several components show counts and totals. No radius for a cylindrical or spherical face.
- Preselection (agreed with `a57f16826189d63b4`): tools take the same ids through `CommitScene::component`; the accept filter is theirs.
- wgpu (read): no face, edge or vertex picking or highlight in the 3D viewport; only whole instances and the grid list. Not fixed.
- Behaviour to know: with the filter set back to All, a component selection stays selected but is not drawn. Delete and duplicate ignore component ids.
- Tests: `🧪️tests/🔬️unit/🧩️component-picks` (suite `commands-engagement`), inspection panel unit test. No host TypeScript test for the multi-object highlight.

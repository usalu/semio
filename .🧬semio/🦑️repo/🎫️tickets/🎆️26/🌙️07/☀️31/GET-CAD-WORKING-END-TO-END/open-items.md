# Open items: Get CAD Working End to End

Read-only audit of the ticket docs (no builds, no tests, no git writes). Status is the last evidence in the docs, latest-dated section preferred. File names are given without their emoji prefix. Section references use the heading or item named in the source file. "Verified" means a concrete result (run, count, exit code) is recorded in a doc; a doc that says "pending" or "not run" is not evidence.

Acceptance criteria used: RB = Rust builds and tests (engine, artifact, extensions, hub compositions, dev variant); TS = TS packages build and test; PL = plugin loads in s and exposes its artifacts; EN = editor interactions in the browser, en; DE = same, de.

## Open or unverified items

| # | Criterion | Item | Evidence (file:section) | Last known status | Suggested owner |
|---|---|---|---|---|---|
| 1 | RB | Interaction crate: `every_interaction_asset_on_disk_is_embedded` died with EINTR, never confirmed green | interactions.md:Run results | unverified | cad editor Rust |
| 2 | RB | Interaction crate: kit, transform, engagement command, editor crates and `the_engagement_hud_counts_the_threaded_cad_selection` not run | interactions.md:Run results | not-run | cad editor Rust |
| 3 | RB | Artifact workspace `cargo test --workspace --no-fail-fast` never completed; last counts 466 pass / 94 fail (t12), 321 pass / 25 fail (t13, 19 targets) | rust-artifact.md:Interim test counts | fail (last known) | cad editor Rust |
| 4 | RB | Editor suites after the split (cad_editor_commands 35, _import 25, _history 26, _view 32 tests) never run | carving.md:4 Editor lib test; fixture-crate.md:Measured vs unmeasured | not-run | cad editor Rust |
| 5 | RB | History/reload: documents_reload_identically, history_edits_end_to_end, conflict_history_edits_end_to_end, child_history_edits_end_to_end; last run failed (truncated replay at offset 37); codec fix verified only at mutations level | history-reload.md:1 and Update (items 1, 3, Editor-level run) | fail (last known) | cad editor Rust |
| 6 | RB | Cold-replay document owners (CadPlayApp override) for history Report replay: edited, never compiled or run | history-reload.md:Item 3 root cause | not-run | cad editor Rust |
| 7 | RB | Child-edit lane: CadChildEditWork and batch capabilities written, never compiled or run; retained-audit last exit 1, rerun unverified | child-edit-work.md:Steps 1-5, Open; duplicate-drag.md:B | not-run | cad editor Rust |
| 8 | RB | Child-edit design blockers: ChildEmitPreparation authority is private; per-child qualification and pipeline refactor not done | duplicate-drag.md:Order "implement the generic child-edit work" | open (design) | framework |
| 9 | RB | Duplicate-panic fix (Drop on CadDispatchCtx) and two armed-view tests written, not compiled | duplicate-drag.md:Fault 1, Tests added | unverified | cad editor Rust |
| 10 | RB | Import with progress and cancel (import_and_progress, 18 tests), DWG route, per-window progress: written, never completed | io-progress-paging.md:Status; prior-findings.md:1, 2 | not-run | cad editor Rust |
| 11 | RB | Chooser = admission law test (Rust) and load_raw_request accept-string assertion written, not run | browser-io-panels.md:Chooser = admission | not-run | cad editor Rust |
| 12 | RB | Localization Rust tests for panels, kit, modes, interaction, editor not run; German catalogue test not run | localization.md:What ran | not-run | cad editor Rust |
| 13 | RB | Stubs: inferences rerun failed to compile (framework in-flight edit); construct-query rerun not run | stubs.md:Open; stubs.md:e | fail (compile) | framework |
| 14 | RB | Stubs: pane-addressed window command test not run; Rust subject adapter for the 74 Python scenarios not run through repo runner | stubs.md:f, Open | not-run | cad editor Rust |
| 15 | RB | Localization leftover: default node label `Node {n}` stored in English | localization.md:Not done; Open and for others | open | cad editor Rust |
| 16 | RB | Interaction count unreconciled (60 JSONs vs 62 driver test vs 63 commit cases) | feature-inventory.md:Open items; interactions.md:Run results | unverified | cad editor Rust |
| 17 | RB | Engagement HUD `N selected` shows 0 off the render path (old note) | prior-findings.md:10 | unverified | cad editor Rust |
| 18 | RB | Later cad edits (localization, carve split, child-edit, boolean) uncompiled since the last clean workspace check | rust-artifact.md:Update; localization.md:What ran | unverified | cad editor Rust |
| 19 | RB | Framework crates not checked after projection-label and wgpu edits: cad-modes, cad-editor, puzzle-3d/5d, bim viewer; window-kits host tests inconclusive | keys-projection.md:Cargo results, State at HOLD | unverified | framework |
| 20 | RB | Extension workspaces (aec-building, spatial-shape, aec-building-structure, aec-building-energy): tests not run, static review only | rust-hub-extensions.md:Order 2, Update | not-run | hub/extension |
| 21 | RB | semio-hub-cad: two assembly tests fixed (code renames, composer claims); rerun not confirmed | rust-hub-extensions.md:Root causes fixed | unverified | hub/extension |
| 22 | RB | semio-hub-stdio-cad: no own tests, not run | rust-hub-extensions.md:Order 3 | not-run | hub/extension |
| 23 | RB | Dev cad step_session test rewritten to the current API, not run; wasm BrowserSession port not compiled | rust-hub-extensions.md:Order 4, Update (dev cad wasm BrowserSession ported) | not-run | hub/extension |
| 24 | RB | `descriptor_is_fresh` tests waiting for a fresh extension and hub wasm build | rust-hub-extensions.md:Order 5 | not-run | hub/extension |
| 25 | RB | Hub wasm last built 16:14 (301 MB); source moved since; final rebuild still needed | coordination-plan.md:2026-11-29 16:14; wasm-browser.md:State at HOLD | unverified (stale) | hub/extension |
| 26 | RB | Four extension wasm rebuilds never completed after HOLD; only 02:47-era extension wasm exists | wasm-browser.md:State at HOLD | fail (stale) | hub/extension |
| 27 | PL | Committed descriptors (hub and 4 extensions) differ from staged output; not refreshed | wasm-browser.md:Status 15:15; localization.md:Open | fail | hub/extension |
| 28 | TS | Localization law (Python): 8 defects, all 4 extension descriptors (2 labels each) | localization.md:What ran | fail | hub/extension |
| 29 | PL | Extension installs 404 on 6020 (aec-building-energy, aec-building-structure); program load failed; folders missing after restage | wasm-browser.md:2026-11-30 probe-add3; coordination-plan.md:2026-11-30 03:30 | fail | hub/extension |
| 30 | TS | Final full `repo typecheck` over all cad files not rerun (killed by HOLD); three io-test errors fixed by hand, not proven | typescript.md:Current counts, Open | unverified | TS |
| 31 | TS | cad-js vitest 363/363 predates the later localization, interaction-commit and catalog-receipt changes; not rerun | typescript.md:Current counts | unverified (stale) | TS |
| 32 | TS | Projection and REPL German: wgpu shell projection chrome keeps English literals; r3f gizmo and view-template labels English | keys-projection.md:3 Open; browser-io-panels.md:Follow-up (Projection row) | fail (de) | TS |
| 33 | TS | r3f vitest registry test (gizmo-specs-and-view-templates) and instance-title (jsdom) not run | keys-projection.md:3 Verification | not-run | TS |
| 34 | PL | Real `repo run ... --dry-run` after the generated-import contract fix not rerun; graph read proven only by pure tests | zero-touch.md:Follow-up 1 (Not run) | not-run | infra |
| 35 | PL | `ensurePlaygroundEngines` not run end to end (needs cargo and wasm-bindgen) | zero-touch.md:Open | not-run | infra |
| 36 | PL | Zero-touch not run on Windows or Linux (cross-platform rule) | zero-touch.md:Open | not-run | infra |
| 37 | PL | Catalog generated before the engines edit may lack cad engines; regenerate needed | zero-touch.md:Open | unverified | infra |
| 38 | PL | Catalog receipt cannot see a new deep crate (depth over 4) unless fully regenerated (known limit) | typescript.md:Follow-up round 3, Limit | open (known) | infra |
| 39 | EN | Add Object (palette and Catalogue row) refused with `interactive-job.worker-continuation`; cause text dropped in the retained full-operation path; root cause not confirmed | wasm-browser.md:2026-11-30 probe-add3; duplicate-drag.md:Add Object; browser-io-panels.md:Panels live DOM truth | fail | cad editor Rust |
| 40 | framework | Refusal notice carries only the code, not the cause (fix naming the failed condition written, uncompiled) | duplicate-drag.md:Update after HOLD; prior-findings.md:2 | fail (cause hidden) | framework |
| 41 | EN | Gumball drag leaves Inspection Position unchanged; handle found but no commit; cause split between plugin panic under armed Dislocate and selector | wasm-browser.md:Product fault list 17:20 #3; duplicate-drag.md:Fault 2 | fail | browser |
| 42 | EN | Duplicate Object panics the plugin (OrderedMap drop) in browser; fix uncompiled; Duplicate and Delete rerun pending | wasm-browser.md:Product fault list 17:20 #1; duplicate-drag.md | fail (last known) | cad editor Rust |
| 43 | EN | Construct interaction (palette Wall, Actions rail, Catalogue Wall) never confirmed; `#cad-step` read empty | wasm-browser.md:2026-11-30 probe-add3 (Construct selectors); journey-coverage.md:H | unverified | browser |
| 44 | EN | Editing journey (cad-journey-editing.ts) red: add, gumball, duplicate, delete, construct; no full pass | wasm-browser.md:Status 15:15 Open, State at HOLD | fail | browser |
| 45 | EN | History journey not rerun en after the click fix | wasm-browser.md:Status 15:15 Open | not-run | browser |
| 46 | DE | Editing and history journeys not run in de | wasm-browser.md:State at HOLD | not-run | browser |
| 47 | EN, DE | Valid OBJ and STEP import refused `plugin.internal` (both languages); root cause unknown; large-import change not in any hub | browser-io-panels.md:Final runs; Large-import agent note | fail | cad editor Rust |
| 48 | EN, DE | Oversize import (20 MB): shell refusal only in console, no cad notice; wedges the next chooser | browser-io-panels.md:Final runs | fail | framework |
| 49 | EN, DE | Cancelled picker after oversize: not rerun after the large-import change | browser-io-panels.md:Final runs | not-run | browser |
| 50 | EN, DE | DWG import: any real DWG exceeds the 48 KiB ceiling; ceiling decision (4 MiB option) pending | browser-io-panels.md:Coordinator follow-up, Final runs | unverified | cad editor Rust |
| 51 | EN, DE | Panels: Inspection edit has no input by design; edit path (Translate Selection form) unconfirmed; Projection click step fails (Window Options overlay intercepts pointer) | browser-io-panels.md:Panels live DOM truth | fail | browser |
| 52 | DE | Panel tab label: live German "Dokument" (framework) vs cad source "Artefakt"; decision not recorded | browser-io-panels.md:Follow-up round | unverified | cad editor Rust |
| 53 | EN | Demo load 28 to 32 s after navigation; native record count and budget (65,247) unmeasured; load_budget test uses the browser value as ceiling | wasm-browser.md:Status 15:15 (First load); demo-load.md:Unverified | fail (performance, unmeasured) | cad editor Rust |
| 54 | EN | Browser memory: wasm memory and renderer RSS not measured; JS heap 92 to 135 MB (one run) | browser-io-panels.md:Memory | unverified | browser |
| 55 | EN, DE | 60 interaction commits, undo and redo, palette commands, presence (two contexts), references not in any journey; journey-coverage draft has 7 steps | journey-coverage.md:Summary, Coverage | not-run | browser |
| 56 | EN | Demo example not in the "Set Active Example" picker; which list is live unverified | journey-coverage.md:L | unverified | cad editor Rust |
| 57 | EN, DE | Viewer role: no plugin entry point found that opens a viewer (menu or CLI); viewer.manifest unclear | journey-coverage.md:I, Open items; feature-inventory.md:Open items | unverified | cad editor Rust |
| 58 | kernel | edit.split on the union operand rejected by the kernel (imprint cycle); boolean fix (imprint-face-pairs) not confirmed on the interaction path | rust-artifact.md:G; interactions-gaps.md:3; boolean-slit.md:Finding, Fix | fail (last known) | kernel |
| 59 | kernel | Split and trim of derived solids via slab booleans: lane run failed identically; split and trim cases of union, extrusion, loft not run after the fix | interactions-gaps.md:3 | fail (last known) | kernel |
| 60 | kernel | Loft and sweep volume fix (dropping volumeBy mesh) written, not compiled; fixtures still use mesh | interactions-gaps.md:2 | unverified | kernel |
| 61 | kernel | Differential boolean matrix (258 cases) not finished on final code (first version 16 of 258 failed) | boolean-slit.md:Counts | unverified | kernel |
| 62 | framework | Framework 64-entry history ledger saturates after about 30 interactions; no compaction | prior-findings.md:7 | open | framework |
| 63 | framework | Wasm release crates at or near the 4000-line cap (boolean 4000/4000, others 3928 to 3999) | prior-findings.md:6; boolean-slit.md:Source cap | at risk | framework |
| 64 | framework | Framework echo cost: three guest turns per hover, whole-surface republish of the paged mesh lane | prior-findings.md:8 | open | framework |
| 65 | infra | Graph-plan cold load over 4.4 GB and over 16 min; 1,536 MB target not met; packing did not lower the peak | graph-packing.md:6; graph-memory.md:5 | fail | infra |
| 66 | infra | Unit ceiling entries (semio_hub_cad 1,581 MB etc.) not re-measured after the carve; enforcement still `report` | carving.md:4 | unverified | infra |
| 67 | infra | Warden live proof of unadmitted-tree claim against real tools; slice-pool, Ready and ingress suites not run | warden-repair.md:Not run, Open or unverified | not-run | infra |
| 68 | infra | Dev host 6020 served a stale hub from 00:21 to 00:27; restage needed after every hub change | coordination-plan.md:2026-11-30 00:28 | unverified | infra |
| 69 | infra | Wave 4 (suites, notice-cause, stage, ts, open-items) assigned at 03:30; no results recorded in the ticket docs | coordination-plan.md:2026-11-30 03:30 | not-run | infra |

## Verified passing

- Rust, workspace check: `cargo check --workspace --all-targets` for the whole cad workspace, 0 errors (run 13). Evidence: rust-artifact.md:Runs and coordination-plan.md:2026-11-29 03:11.
- Rust, interaction commit table: every model-definition interaction reaches a committable state, 60 of 60 (was 57); commit table test passes; 1 of 24 tests in the crate failed (EINTR, row 1). Evidence: interactions.md:Run results.
- Rust, boolean after fuse: `semio-framework-3d-brep-boolean-unit-tests --lib`, 23 passed, 0 failed (final code, admitted compile). Evidence: boolean-slit.md:Counts.
- Rust, persisted-parent codec: `persisted_parent_operation_bytes_are_accepted_by_the_original_native_receiver`, 1 passed. Evidence: history-reload.md:Result of the narrow codec run.
- Rust, outcome vectors: `committed_no_op_and_rejected_vectors_match_production`, 1 passed (109 filtered). Evidence: stubs.md:j.
- Rust, io library: 18 passed. Evidence: stubs.md:a.
- Rust, typology: 25 passed (3 new); picking: 46 passed. Evidence: localization.md:What ran.
- Rust, cad-commands doctest: ok. Chooser, import-admission, open-file, load-raw: 4 passed. Evidence: rust-artifact.md:Runs (d1.log, n2.log).
- Rust, native build ceiling: unit-ceiling 13 passed; ceiling-cancel 3 passed. Evidence: carving.md:3 and 4 (admission tests).
- TS, cad-js vitest: 363 of 363 passed in 13 of 13 files (one worker, before the later changes; see row 31). Evidence: typescript.md:Current counts.
- TS, brepjs and OCCT counterpart of the interaction fixture: 41 of 41 passed (earlier), 42 of 42 passed (later). Evidence: interactions-gaps.md:1 and 3.
- TS, r3f chunkkey (labels en and de): 104 of 104 passed. Evidence: typescript.md:Current counts.
- TS, repo test-file router self-test: 29 of 29 passed; vitest routing: 3; production bundle: 1; layering ownership: 5. Evidence: typescript.md:Current counts.
- TS, cad playground registration: 3 passed. Evidence: typescript.md:Dev launch path.
- TS, Storybook cad spec: 2 of 2 green, 5 of 5 consecutive runs. Evidence: typescript.md:Current counts.
- TS, step-session laws against the real cad_geometry wasm: passed in 174 ms (driver). Evidence: typescript.md:Current counts.
- TS, artifacts suite (vite inventory): 45 of 45 passed. Evidence: typescript.md:Follow-up round 2, item 2.
- TS, generated-import contract: 2 of 2 passed. Evidence: typescript.md:Follow-up round 2, item 1.
- TS, catalog freshness: 2 of 2 (round 2), 3 of 3 with receipt (round 3). Evidence: typescript.md:Follow-up rounds 2 and 3.
- TS, produced-outputs: 4 of 4; playground engines: 3 of 3. Evidence: zero-touch.md:Tests.
- TS, localization subset (renderer, artifact, stately, actions, runtime): 232 of 232 passed in 5 files; core-vec, geometry, layering, inferences: 71 passed in 3 files. Evidence: localization.md:What ran.
- TS, cad io formats (bun): 5 passed. Evidence: io-progress-paging.md:Status.
- TS, stubs: typed-fault and fixture tests: i 3 passed (bun), k 3 passed (bun), l 20 passed (bun), m 2 passed (vitest, placeBeam and placeRailing actions). Evidence: stubs.md:i, k, l, m.
- Rust, stubs: expression-operator fixture (h) 7 of 7 passed in the interaction-spec lib, with an independent Python oracle passing. Evidence: stubs.md:h.
- TS, projection labels (en and de, shared fixture): 3 passed, 73 expects. Evidence: keys-projection.md:3 Verification.
- Python, interaction languages oracle: 60 specs, 615 texts, 0 defects. Evidence: rust-artifact.md:Update.
- Python, interaction unique-keys law: 60 interactions, 9 definitions, 0 defects. Evidence: keys-projection.md:1.
- Python, retained-audit oracle: exit 0, 39 CAD routes validated, with 9 and 13 negative fixtures rejected. Evidence: io-progress-paging.md:Verdicts 5 and Status.
- Python, Python reference scenarios through the host stub: 74 of 74 passed. Evidence: stubs.md:Open.
- Browser, boot and surfaces (en): 6 of 6 PASS on the 16:14 hub (no page errors, 4 windows non-blank, tree 25 objects, select, hover, language). Evidence: wasm-browser.md:Status 15:15; wasm-browser.md:Product fault list 17:20.
- Browser, palette row click reaches addObject (mouse and Enter identical): verified, no product fault. Evidence: palette-click.md:Browser result.
- Browser, palette select-on-open test: 10 of 10 passed. Evidence: palette-click.md:Stale query.
- Browser, io journey (en and de): 8 of 12 each; passes include open example, Save Current as STEP, OBJ and STL, Export Document, picker row, DWG typed refusal, unknown format. Evidence: browser-io-panels.md:Final runs.
- Browser, viewer journey: 5 of 5 (en and de). Evidence: browser-io-panels.md:Follow-up round.
- Browser, panels (en and de): Inspection property rows (7 labels), Window Options Sun group, Utilities (Dislocate), Settings language PASS; Projection label check PASS after settle. Evidence: browser-io-panels.md:Panels live DOM truth.
- Infra, warden: main file 75 of 75; swap-churn 4 of 4; healthy-paging 2 of 2; grant-shelter 2 of 2; containment 8 of 8; tree 2 of 2; out-of-memory replay 4 of 4. Evidence: warden-repair.md:Results.
- Infra, gate: warden-hold 3 of 3; gate 34 of 34; shipped-policy 1 of 1; plain-cargo admission 3 of 3. Evidence: warden-repair.md:Results.
- Infra, graph packing: packed-rows suite 5 of 5 tests; 11 existing graph suites passed; 12 load-layer suites passed (12 of 12). Evidence: graph-packing.md:2 and 3.

## Contradictions or stale notes

- ticket.json summary states CAD playground runs end to end with a Playwright smoke and no page errors. Current docs show editing red, Add Object refused and extension installs 404 (rows 29, 39, 44). Stale.
- coordination-plan.md (2026-11-29 03:45) marks localization done and says its Rust panels, kit, modes, interaction and editor tests are covered by the workspace run. The workspace run never completed (rust-artifact.md) and localization.md lists those tests as not run, with 8 red law defects.
- Palette row click: wasm-browser.md (15:15 to 23:38) lists it as a product fault candidate; palette-click.md withdraws it after a browser run. The Add Object refusal (row 39) is a separate fault and still open.
- Gumball cause: duplicate-drag.md says the plugin panics on every gumball tick under an armed Dislocate (probable main cause); wasm-browser.md says the drag misses the handle (selector). Both unconfirmed (rows 41, 42).
- Unsupported commit families: feature-inventory.md, prior-findings.md (01:47) and journey-coverage.md (draft) list 17 Unsupported families and 5 stopping interactions; interactions.md (12:31) reports them fixed, with the commit table passing 60 of 60. interactions.md is newer and is taken as current; the commit-table test itself is not green (row 1).
- DWG: stubs.md:g says a DWG import route was added; feature-inventory.md and journey-coverage.md say DWG is not routed; browser-io-panels.md says the typed refusal comes from the 48 KiB ceiling. Row 50.
- Notice code spelling: the staged hub uses `cad.import-unknown-format` (hyphen); source uses `cad.import.unknown-format` (dot). Source is correct; staged hub predates the rename.
- Panel tab label: cad source says "Artefakt"; the framework shows "Dokument" in German (browser-io-panels.md). Row 52.
- Retained audit: io-progress-paging.md reports exit 0 after the stale-pin fix; prior-findings.md:5 says the `$defs.CadRetainedJobs` definition is missing (stale); child-edit-work.md reports the last run exit 1 after new edits.
- Typecheck counts: typescript.md reports 3 io-test errors (now fixed by hand) and cad_geometry present; localization.md reports 3 errors in semio session tests and a missing cad_geometry binding in the dev cad package. The two timelines do not match; no full run is recorded after either.
- Feature-inventory and journey-coverage.md describe the pre-change import accept list (`.dsl`, `.spk`, `.ops`) and a 7-step draft journey; browser-io-panels.md changed both (chooser admission and io, panels, viewer journeys). Those two reports are stale.
- prior-findings.md (01:47) lists operation progress, panel paging and the retained-audit definition as missing. Panel paging (`panel_pages`) was removed deliberately (browser-io-panels.md, io-progress-paging.md item 3); the other two are addressed in source but not verified.
- zero-touch.md part one reports the real graph dry run exiting 75; the follow-up says the cause is fixed, but the dry run was not repeated (row 34).

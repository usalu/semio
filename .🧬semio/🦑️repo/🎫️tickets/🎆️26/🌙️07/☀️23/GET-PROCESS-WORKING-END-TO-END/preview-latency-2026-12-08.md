# Placement preview latency (2026-12-08)

Defect: in Chrome, the first ghost appeared about 3.3 s after arming a capability, and each later pointer move updated it after about 1.6 s. Target: under 16 ms of editor work per hover.

## Method

The benchmark is the native test `placement_latency` in `✏️editor/🧪️tests/⏱️placement-latency/🦀️.rs`. It is mounted as a module of the `process3d_undo_latency` target, because a new `[[test]]` entry is invisible to the snapshot until its ~30 min full re-verify.

- It loads the demo document (4 steps, 3.0 x 0.2 x 0.3 m box stock) and installs the four shipped extension catalogs (12 machines).
- It adds the robotic `sixAxisMill`, resizes the stock to 2.6 m so the reach rule passes, and arms `mill` through `placeCapability`.
- It then runs 24 `worldPointerMove` actions. After each it renders exactly the bodies the settled `ui_scope` dirties, as the host does.

Command: `repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-process-process3d-editor --test process3d_undo_latency placement -- --nocapture --test-threads=1`.
Raw logs: `🗑️generated/preview-latency-bench-9.txt` (before), `-17.txt` (after).

## Profile before (native, per move)

| Phase | ms |
|---|---|
| `worldPointerMove` dispatch and settle | 20.7 |
| main window body (ghost, status line) | 1.3 |
| artifact panel | 1.0 |
| **catalogue panel** | **394** |
| **workshop panel** | **403** |
| inspection panel | 0.25 |
| engagements and measures | 0.06 |
| total | about 821 |

The placement assessment ran 2 times per move. The browser's 1.6 s is the same shape on slower wasm.

## Root causes

1. **A hover dirtied the whole UI.** The hover's `Emit` carried the default `UiDirtyScope::Full`, so the host re-rendered the catalogue and workshop panels on every pointer move. They account for 800 of the 821 ms.
2. **Catalog JSON was decoded on every panel render.** `installed_catalogs` parsed the roughly 270 KB contribution pack, with its nested `machinesJson` strings, on each call. The catalogue panel called it once per catalog section (via `catalog_label`) and the workshop panel once more. That is 5 or more full decodes per render.
3. **The placement was assessed twice per render.** `render_with_placement` (status notice) and `render_scene` (ghost) each called `assess_placement`.
4. The 359 ms on the very first main render is the demo's one-time kernel replay. It is cached afterwards, so it is not per-hover work.

## Fixes

- `✏️editor/🫧️transient/👆️placement/🦀️.rs`: `PlacementWork` narrows a `WorldPointerMove` emit that carries no effects or mutations to `UiDirtyScope::Partial { window_bodies: [main], utilities/tools/engagements/measures/labels: false }`. Arming (`PlaceCapability`) keeps its full scope.
- `✏️editor/🧰️kit/🦀️.rs`: `installed_catalogs` is memoized per pack, content-compared, and returns `Arc<Vec<MachineCatalogs>>`. There is a new work counter, `catalog_decodes()`. `catalog_machine` and the workshop panel use the shared roster.
- `✏️editor/📌️panels/🛍️catalogue/🦀️.rs`: resolves the roster once per render instead of once per section.
- `✏️editor/🎭️modes/✏️edit/🪟️windows/🪚️workpiece/👆️placement/🦀️.rs` and `…/🦀️.rs`: `render_with_placement` assesses once and feeds the shared `PlacementAssessment` to the new `notice_of` and `ghost_json`. `preview_json` and `placement_notice` remain as one-line wrappers. A new counter, `assessments_made()`, is exposed for tests.

## After (native, per move)

| Phase | ms |
|---|---|
| `worldPointerMove` dispatch and settle | 20.8 |
| main window body | 1.26 |
| other panels | 0 (not dirtied) |
| total per hover | 22.6 |

- Assessments per move: 1.00 (was 2).
- Bodies rendered per move: 1.00 (was 5).
- Catalog decodes during hovers: 0.
- Catalogue render: 3.6 ms (was 394). Workshop render: 5.1 ms (was 403).
- A baseline pointer move under the `select` utility, with no placement armed, costs 17.1 ms. About 17 of the 20.8 ms dispatch is framework command admission and settle in the test harness, independent of placement. The editor's own hover work is therefore about 3.7 ms (transient plus assessment) plus 1.3 ms (render), about 5 ms, under the 16 ms target.
- Native total per hover fell from about 821 ms to about 22 ms (37 times). The browser should drop from about 1.6 s to a small multiple of the roughly 5 ms editor work plus framework dispatch. It is not yet re-measured in Chrome.

## Open item

The roughly 17 ms framework dispatch and settle per command (`dispatch_fixture_action`, reserved admission, typed-operation settle) is outside this ticket's area. It is the next place to look if browser latency is still above a few frames. The first hover still pays the one-time kernel replay of about 350 ms for the demo.

## Regression tests

Both are in `⏱️placement-latency/🦀️.rs`, serialised by a mutex and robust to CI noise, since they assert counts plus a generous time bound.

- `placement_hover_on_the_demo_with_every_extension_catalog_is_bounded` asserts, over 24 moves:
  - every settled scope is a narrowed `Partial` (no utilities, tools, engagements or measures);
  - exactly 1 body is rendered per move;
  - exactly 1 assessment is made per move;
  - 0 catalog decodes happen;
  - total time is under 250 ms x moves;
  - the ghost is present on every move with state `warning`, identical to before.
- `panel_renders_reuse_the_decoded_extension_catalogs` asserts that repeated catalogue and workshop renders decode the pack 0 times.

Both passed on the final run. I did not run the other affected suites (`process3d_panels_catalogue`, `process3d_panels_workshop`, `process3d_workpiece_window`, `process3d_interaction_behavior`, the `…/🧪️tests/🔬️unit` target and the other `semio-s-artifact-process-process3d-editor` targets). The `installed_catalogs` return type changed to `Arc<Vec<_>>`. The callers I grepped use `.iter()`, so they should compile, but that is unconfirmed.

The full-crate run (`-p semio-s-artifact-process-process3d-editor`, log `🗑️generated/preview-latency-suite-1.txt`) did not complete. It stopped on ENOSPC in the shared compiler image while building `semio-s-spatial-kernel-semio-session`, and `semio-s-artifact-stdio-step-cc1` failed to compile with an unused-imports/`document_load_fault` diff from someone else's in-flight framework edit. That is not caused by this change. The other suites remain to be run once the build is clean.

## Editor crate results so far (per-target serial runs, logs `🗑️generated/preview-latency-suite-3-*.txt`)

- `--lib`: 46 passed, 0 failed.
- `--test original_host_configuration`: 1 passed.
- `--test process3d_undo_latency placement` (the two new latency tests): 2 passed (run before these).
- `--test process3d_bearbeiten_pane_smoke`: compile failure in the editor lib. The unresolved imports `process3d_envelope_refusal_code` and `process3d_envelope_refusal_params` from the `process3d_host` crate come from another agent's concurrent edit to `store-preparation`/host, not from this change.
- Not run: `process3d_example_archive_door`, `history_archive_door`, `interaction_behavior`, `operation_progress`, `panels_artifact`, `panels_catalogue`, `panels_inspection`, `panels_workshop`, `production_and_clipboard`, `workpiece_mesh_import`, `workpiece_window`. A first all-in-one run died on out-of-space link errors, and the coordinator then stopped the detached per-target script. The coordinator will re-run the suite centrally once the concurrent edits land.

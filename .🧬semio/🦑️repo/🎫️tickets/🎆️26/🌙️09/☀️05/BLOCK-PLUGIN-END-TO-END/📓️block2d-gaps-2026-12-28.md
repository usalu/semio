# Block 2D gaps, 2026-12-28

`H` = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost`, `A` = `✏️s/🔌️plugins/🧱️block/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any`.

## State per gap

1. **Press and drag selects and moves: works.** The host runs it on canvases whose meta layer declares `pickDrag`. Evidence: `H/🧪️tests/✊️pick-drag`, and a Chrome run of the real `Canvas2dHost` (`interactionSelect`, then `translateSelection {ids:[handle:b], dx:10, dy:-20}` from one drag).
   - The transform overlay does appear: the same run shows it after the selection. By code, it needs the window utility register to be untouched, which holds because the Block 2D board declares no utilities; an explicitly written window utility would hide it.
2. **Marquee: works.** Meta `localDrag: "rectangle"` on a `pickSelect` canvas. Evidence: same test (judged against `d3-polygon`) and Chrome run. Behaviour change: a left drag on empty canvas now draws the marquee; panning is right or middle drag, space drag, wheel. Shift adds.
3. **Arrow nudge: works in the host.** Meta `nudge: {step: 1, large: 10}` (canvas units, 100 per document unit). A burst is sent as one `translateSelection` 400 ms after the last key is released, with `free: true` so it does not snap to the rim. Evidence: test and Chrome run (Right Right Up gives `dx:2, dy:-1`). The document and inspector update when the burst ends; the canvas shows ghost rings meanwhile. Ctrl-drag on the gumball now also skips snapping (`free`).
4. **Example switch: no code change.** The framework keeps the replaced document as the undo target when it holds anybody's work (`keep_load_effect` in the plugin's children staging, called for retained `setActiveExample` publications). The earlier note ("LoadDocument has no undo entry") was wrong. No existing test covered example switch then undo (nearest: `a_whole_document_load_is_one_undoable_step`, `an_undone_load_restores_member_and_checkpoints_of_a_composed_document`, store `📥️kept-document`). Added `switching_the_example_over_an_edit_keeps_the_edit_one_undo_away` in `A/✏️editor/🧪️tests/🔬️unit`. **Not run yet: the gap is unproven until it passes.**
5. **close_step anchor: fixed** (the rest of the audit is below). The source was right: the Store preparation trait is `close_step(&mut self, effect: &mut RetainedAllocationEffect<'_>)`. The Block audit expected the removed `grant.retained_grant()` form. It now expects the exact delegation, checks that the framework trait still declares that signature, and has a hostile mutation for it.
6. **Camera persistence: missing.** Other editors keep the camera (Block 3D and 5D in the config lane, raster in window config), Block 2D keeps it only while the window lives. It needs a config mutation, a config store preparation and five schema files (or a window config of about 1000 lines as in flow). Note for whoever does it: the scene must then stop publishing `framing` once a camera is saved for the open node kind, or the fit overwrites it. `move-camera2d`/`scale-camera2d` edit the shared document and are not the right home.
7. **Fixture tests: written.** `A/✏️editor/🧪️tests/🧫️fixtures/🔣️surface.json` with `🧪️tests/🟦️.ts` (3 pass: keybindings, framework chords, palette) and four Rust tests (chords and palette, context menu, clipboard text round trip, example undo; not run yet). No shortcut conflict: the editor binds delete, backspace, mod+d, n, shift+n.

## Verification

- 284 vitest and 38 bun tests of `H` and Block 2D pass (`🔩️block2d-canvas-vitest.mjs` in this folder; `bun test` cannot run the `vi.stubGlobal` files).
- Rust: the build agent reported no errors in the Block 2D crates at 20:22. After that: one inspector trigger change and the appended tests, not compiled.
- Chrome fixture: `🧪️block2d-canvas-fixture.tsx`, built and served by `🔩️block2d-canvas-fixture.sh`.

## Follow-up: touch (375 by 812, real CDP touch input, real `Canvas2dHost`)

One finger was drawing the marquee; fixed. `🧪️block2d-canvas-touch.ts` (server: `🔩️block2d-canvas-fixture.sh`) shows:

- One finger on empty canvas pans (camera y 0 to 20 for 60 px at zoom 3). Two fingers zoom (3 to 9). Press-and-drag on a handle selects and moves it, and drags an already selected one through the gumball. The page does not scroll under the canvas (scroll stays 0,0; a control swipe below the canvas scrolls 185 px).
- Touch marquee: only while selections add up (gesture bar "Add to selection", or the window's selection mode). The bar now also appears on `pickDrag` canvases with a selection, so it needs one selected handle first. Long press stays the context menu.
- The gumball overlay got `touch-none`, so a touch on it cannot pan the browser page.

Canvases that pan with the left button on a `pickSelect` canvas, or did before: Flow preview, Block 5D editor, stdio DWG viewer, Block 2D editor. Only Block 2D declares `pickDrag`/`localDrag`, so the other three behave as before. FEM 2D and the Block 2D and 5D read-only canvases use `leftDragPans` without `pickSelect` and are unaffected. Block 2D's marquee on mouse drag is wanted (multi-selection of handles).

## Follow-up: publication-authority audit

It passes now: `validated Block publication authority; apps=Block2dPlayApp:20,Block3dPlayApp:39,Block5dPlayApp:25; hostile=21`. Run with `repo tools exec --light bun -- <ticket>/🟦️block-authority-audit.ts` (the package script itself refuses a direct start; the runner executes its text without the example suites).

**No real violation found.** The framework enforces lanes at publication (`📬️typed-operation-unit`: every non-empty mutation lane must be declared), and factory registration demands exactly one contract per tool.

| Rejection | Wrong side | Evidence |
| --- | --- | --- |
| `close_step(grant.retained_grant())` missing (all) | expectation | Store preparation trait declares `close_step(effect)`. |
| `ToolExecutionContract::bounded_first_step` missing (all) | expectation | All three use `resumable`, which has the same five bounds, per-operation cancellation and freshness validation; the framework accepts the shape. The law now allows only the two bounded constructors, forbids hand-filled records, and checks those two guarantees in the framework source. |
| proof macro missing (3D) | expectation | 3D implements the same trait method by hand because it has a second factory. The law now compares the proven tool ids with the route list and demands a concrete factory type for every proof, for all apps (new check). |
| 17 routes not in the fixture (3D) | expectation (fixture never followed new features) | Each handler read: exports and import pickers emit effects only (`host-only`); import, delete, translate, rotate, patch, drop emit document mutations (`artifact`); duplicate also writes the selection (`artifact`, `interaction`); focus and standard view write the config; `openImportBrep` belongs to the second factory, which the law now reads. |
| `addVortex` lanes (3D) | expectation | The handler writes the selection, which the framework rejects without the `interaction` lane. |

Only the hostile mutation that deletes a contract row changed besides: it no longer requires a trailing comma. Three hostile mutations were added.

## Open

- The wgpu canvas host has none of `pickDrag`, marquee on `pickSelect` canvases, or `nudge`.
- `repo run …:publication-authority-audit` starts a project graph job of about 5 GB; do not use it during a build.
- Touch was tested in Chrome only, not on iOS Safari.

## Follow-up: facade test drift (48 errors) and stale `close_step` text

- Repaired the four facade test files in 2D, 3D and 5D: mutation constructors imported from the `mut-*` crates (new path dev-dependencies in the 3D and 5D facade `Cargo.toml`), `ColdMutation`, the model and field types, the output-slot signatures of the SQLite capability (refusal is still asserted as "error and no value"), and `semio_plugin::__semio_dispatch_PluginApp` (its absence caused the `PublicApps` errors). No test or assertion removed. Parse-checked only; the build agent compiles.
- The scalar config cohort law now expects `close_step(effect)` and checks the framework trait; all its preparation witnesses are present in generation2d. **The law still fails before that**, on its source evidence: "forged bounded reducer factory or compiler witness" for generation2d (`nodeGraphViewport` and others). Not Block, not looked into.
- Not fixed, other plugins: `✏️s/🔌️plugins/➗️mathematical/…/➗️equation/…/📬️store-preparation/🦀️.rs` and `…/📋️forms/…/📬️store-preparation/🦀️.rs` still implement the removed `close_step(grant) -> RetainedCloneStep`, so they cannot compile. The stdio law `🗄️stdio/📇️registry/🧬️contract/✏️editing/🧪️tests` expects that old form too; both of its preparation tests already fail on several counts (also `advance`, and a producer without a preparation).

## Files changed

- `H`: `🗂️layers-session/🟦️.ts`, `🎯️local-select/🟦️.ts`, `🧾️meta/🟦️.ts`, `🔶️scene/🟦️.tsx`, `🟦️.tsx`, new `🧪️tests/✊️pick-drag/🟦️.ts` and `🧪️tests/🧫️fixtures/✊️pick-drag/🔣️.json`.
- `A`: `🧬️schema/📸️snapshot/🦀️.rs`, `✏️editor/🦀️.rs`, `✏️editor/🧮️edits/` (source, fixture, both tests), `✏️editor/🎮️commands/🚚️translate-selection/🦀️.rs`, `✏️editor/📌️panels/🔍️inspection/🦀️.rs`, `✏️editor/🧪️tests/` (unit, new `🟦️.ts`, new fixture).
- `H` follow-up: `🧭️navigation/🟦️.ts`, `🧭️gumball/🟦️.tsx`, `🗂️layers-session/🟦️.ts`, pick-drag test and fixture.
- `✏️s/🔌️plugins/🧱️block/🧪️tests/🔬️typescript-package-commands/🟦️.ts` and `🧪️tests/🧫️fixtures/🧪️publication-authority/🔣️.json`.

## First native 2D run (35 pass, 13 fail); fixes in the frozen copy and the live tree, not rerun yet

| Item | Wrong side | Fix |
| --- | --- | --- |
| a) 8 panel tests, "UI arena has no accepting lifetime registration" | test | `project()` opens `UiArenaFixture`; dev-dep `semio-ui-contract` with `testkit`. The app is fine: actor context admission registers the arena (`dispatch_context_admit_header_step` calls `ui.admit_funded` before the context is usable). |
| b) `renders_inspector_fields` | test | The only `change` binding is the shape select, which is right for a choice. Triggers are now asserted per control kind; no edit was being lost. |
| c) `beginFileImportStaging` | test (framework law) | It and `cancelFileImportStaging` are handled by the framework (`🧵️instance-root`, `🚦️actions`); added to the law's skip list. |
| d) route dispositions | product | 2D `importSnapshot` emits only a document load and notices, so it is `HostOnly`, not `Artifact`. Audit fixture row corrected; audit passes. |
| e) `history_edits_end_to_end` | test | The law looked in the editor folder. Root is now the subset, with its 26 committed mutation cases. |
| f) view jumping to fit on rename | product | The framing revision hashed id, name and variant; now the node kind id only. New test `only_another_document_refits_the_view`. |

The undo test is owned by the edit-path lane.

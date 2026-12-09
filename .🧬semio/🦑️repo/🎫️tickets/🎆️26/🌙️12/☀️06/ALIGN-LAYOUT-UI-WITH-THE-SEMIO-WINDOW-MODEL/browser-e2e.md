# Browser End-to-End Check

## Setup
- The descriptor was built with `SEMIO_OFFLOAD=never SEMIO_LANGUAGE=en repo capacity run --memory=5000 --jobs=2 -- repo ./📜️script.ts components describe layout --profile prototype --facet browser`. It passed after about 52 minutes; the `semio_hub_layout_component` wasm unit needed its grant grown to 7215 MB.
- The playground is started with `SEMIO_DEV_STALE_COMPONENT_POLICY=serve SEMIO_VITE_HMR=0 SEMIO_LANGUAGE=en repo ./📜️script.ts dev playground layout react prototype`.
  - It serves on a per-agent port (61448 here), not the catalogue port 6079.
  - The `.claude/launch.json` entry `layout-react` exits under the preview launcher because `getcwd` fails with EINTR. Running it from a shell works.
- To arm the guest runtime diagnostics, set `localStorage.SEMIO_RUNTIME_DIAGNOSTICS = "1"` and reload.

## Finding: Blueprint Window Never Renders (Reactor Spins)
- **Symptom.** Both canvas windows stay on the `Loading plugins…` skeleton, and the example select shows `No example`.
- **What works.** The Artifact panel shows the Demo document (2 pages, 3 frames), so the document itself loads.
- **Shell side.** `useInitialExampleReadiness` never turns ready, because the boot `onAction(buildActiveExampleAction(..))` promise never resolves.
- **Guest side.** The reactor loops forever with `more-work streak=24000+`, `sources=["reconcile"]` and `effects=0`. The patch tracker shows:
  - `slots=[1:layout-blueprint#g1:--R:ack0/rev0:outNone]`: a reconciler, but no producer, no job, and no revision ever acknowledged.
  - `ready=[g8007:-cr-]`, appearing every other turn.
  - `deferred=[layout-preview, framework.panel.artifact, framework.panel.catalogue, layout.panel.preflight, framework.panel.inspection, framework.panel.history]`.
- **Conclusion.** The first Blueprint window patch never completes, and every other surface is deferred behind it.

## Root Cause and Fix (Blueprint Render Pacing)
- **Not a deadlock.** The slot (`--R:ack0/rev0:outNone`) and the ready entry `g8007` are one reconcile cycle per turn: `reserve_mounted` (generation++), one render call that answers "not ready", then `cancel_and_defer` releases the output (`closing`) and re-arms `pending_render`. 8000+ generations are 8000+ turns of that cycle. The deferred panels wait because the reactor renders one surface per instance at a time.
- **Why it never finished.** The retained `LayoutRenderWork` of the Blueprint/Preview windows is stepped once per render call, and `render_dirty_surfaces` makes one render call per turn. Reproduced natively under the interactive grant (64 items per turn, one render call per turn): the Demo Blueprint needs **13 485** render calls (Preview 13 383), while every panel needs 1. About 8 600 of the paragraph-phase steps (font and shaping work of one "Hello layout" label) dominate. With about four reactor turns per call (surface-name copy handoff), that is the 24 000+ streak seen in the browser and far more to finish.
- **Fix.** `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🪢️members/📥️staging/🖼️render-surface/🦀️.rs`: a retained render-work body now loops `render_with_work_context` inside one render call while the turn's readiness check still admits the next step, and stops on a finished tree, `should_yield`, or a step that spent no work. Measured: Blueprint 13 485 -> 4 605 calls, Preview 13 383 -> 4 541 (paragraph steps consume several grant items each, so the per-turn items grant now bounds the pace).
- **Remaining cost.** The paragraph engine still needs about 8 600 funded steps for one short label; a larger per-turn items grant in the browser shard or fewer steps per glyph/font load would cut it further. Not changed here.
- **Regression test.** `✏️editor/🧪️tests/🔬️unit/🪟️first-render.rs` (mounted in the commands companion crate): a Demo layout instance renders Blueprint, Preview and the Artifact, Catalogue, Preflight, Inspection and History bodies, one render call per host turn under the interactive grant, within 8 192 turns. Pre-fix Blueprint needs 13 485 and fails the bound. `semio-s-artifact-layout-layout-editor-commands-tests first_render`: 1 passed.

## First-Render Cost Profile and Restructure (Demo Blueprint and Preview)
- **Measured before** (one render call per turn, interactive grant of 64 items): Blueprint 4 605 turns, Preview 4 541 (13 485 / 13 383 before the render loop).
- **Where the turns went** (temporary counters, since removed):
  - About 4 000 of the 4 071 Blueprint turns were not rendering at all. They were `close_pending_render_work_on_original` retiring the retained `LayoutRenderWork`: `OriginalRenderWork::close` ran exactly one `owner.step` per host turn, and the first render is only published once that retirement finishes.
  - The render phase itself took about 70 turns per window. Within it, the paragraph pipeline (`FontParagraphCursor::advance` with grant 1, one funded step per layout call) and pinned-data admission (one item and one work unit per record: line-break 3 715 records, the Unicode tables, every cmap segment of 4 fonts) dominated the calls.
- **Fixes.**
  1. `🧵️instance/👷️jobs/📥️staging/🖼️render/work.rs`: `close` now loops `close_step` while a step spends work and the grant, fuel and deadline still fund it.
  2. `🎬️scene/📄️paragraph/🦀️.rs`: `advance_one_batch` runs up to 2 048 micro-steps per funded call, charging one work unit per step (checked against `remaining_work_units` first); `admission_batch` validates up to 16 384 pinned records per step and charges the work by the records it covers; a step is blocked by a pending demand as before.
  3. `🔤️font` admission jobs (font, Unicode, line-break) loop up to `grant` records, with `can_step` still guarding the item grant.
  4. `🖼️render-work/🦀️.rs`: output join copies 16 384 bytes per step instead of 512 (no measurable turn change; the copy grant bounds it).
- **Measured after:** Blueprint 88 turns, Preview 87, every panel 1. Test bound tightened 8 192 -> 128 in `🪟️first-render.rs` (`first_render`: 1 passed).
- **Tried and dropped:** clearing a satisfiable pending demand inside the paragraph batch loop (a ledger `resume`) made the font slot refuse; reverted.
- **Remaining.** About 70 render turns per window end on the 64-item turn grant (each reservation still costs a call). Reaching 64 or fewer needs the ledger to continue past funded reservations.
- **Regression runs.** Layout editor lib: 37 passed. Commands-tests: 108 passed, 2 failed (`export_pdf` x2), the same pre-existing stall documented in `layout-test-status.md`.

## Second Browser Pass (after the render-pacing fixes)
The descriptor was rebuilt and the playground served on port 59289. The Demo now opens with both windows drawn: Blueprint shows the page, the frames and "Hello layout", and Preview shows the clean page. The example select shows `Demo`.

### Works
- **Window Actions (Blueprint):** Zoom to Page, Zoom to Selection, Clear Selection, Select All, Set Selection Mode and Set Granularity. All are window-specific.
- **Select All:** highlights the frames in Blueprint only; Preview is unaffected, as the window model requires.
- **Window Options (Blueprint):** a Page select plus Guides, Margins and Inherited frames toggles. All are window-specific.
- **Tool menu:** lists the app-wide tools Select and Transform.
- **Clicking a frame** with Select selects it.

### Defects
1. **The camera never frames.**
   - On open, the page is drawn with its top-left corner at the window centre: the default camera at (0,0) with no fit.
   - Zoom to Page and Zoom to Selection change nothing visible and raise no error.
   - The Margins toggle checked off with no visible change either, though the dashed box may be the image frame.
   - Suspect: window config changes (`framing`, display flags) do not reach the published `Canvas2dScene` (stale retained render work, or the window render not invalidated by a window-config-only change), and no initial framing request is made on open.
2. **The Inspection panel faults** with three frames selected: `retained surface render fault ... framework.panel.inspection ... nodes: 129 ... max_nodes: 128`.
3. **The Tool popup is covered by the canvas.** The `Tool groups` tabs (Select, Transform) render underneath the Blueprint `application` element, so the Transform tab cannot be clicked. The popup box is visually empty.
4. **Action pane problems.**
   - The status line reads `Page Page 1` (duplicated label).
   - Escape cleared the selection but did not close the Actions pane.
   - The Actions and Window Options panes overlap when both are open.

## Fixes for Second Browser Pass Defects 2 to 4

### Defect 2: Inspection panel node limit
- **Cause:** the inspector built every field row of the document, create, page and frame sections as fixed rows, so a selection of several frames pushed the body past `UI_DOCUMENT_NODES` (128).
- **Fix:** the document, create, page and frame sections now go through `PanelTreeBuilder::window_section` with lazily built rows (`row_section`, `field_rows`, `lazy`). The framework tree windows now cap the first paint and the host scrolls the rest. Only the small `summary` section stays fixed.
- **Tests (Rust, inspection unit tests):**
  - `every_demo_frame_selection_stays_within_the_surface_node_limit` selects 0 to all Demo frames.
  - `a_large_synthetic_selection_stays_within_the_surface_node_limit` selects 1, 3, 50 and 400 frames, with 120 stories and 120 layers.
  - The older field-presence tests now render each section with its own window request (`section_nodes`, `every_section`), because a first paint no longer holds every row at once.

### Defect 3: Tool popup covered by the canvas
- **Diagnosis (not confirmed without the browser):** the canvas bleed is `z-0 isolate`, the footer band is forced to `z-base`, and panels sit at `z-panel`. The stacking order is correct on paper. The best-fit cause is a stuck global `PanelGhost` session: a pointer drag on the canvas starts the session, a missed `pointerup` leaves `[data-ghost="true"]` set, and the chrome under `[data-dim]` stays at `opacity:0; pointer-events:none`. That gives an empty, unclickable popup.
- **Fix:** `PanelGhost` now ends an automatic drag session when buttons are released (`pointermove` with `buttons === 0`), on `pointercancel` and on window `blur`.
- **Test:** `GhostProvider ends an automatic canvas drag session whose pointer release was missed` covers the released-outside and window-blur cases.
- **Still to check in the browser:** `[data-ghost]` on the document, `elementFromPoint` over the popup, and the computed z-index chain. The Command popup was not separately verified.

### Defect 4: Actions and Window Options panes
- **Status text:** `layout_active_page_text` returns the page name, else the localized "Page N" or "Seite N". The engagement status uses it directly, so "Page Page 1" is gone in EN and DE.
- **Escape:** the Window handles Escape through `useShellKeydown`. It closes the last-opened pane (else the highest priority one), consumes the key, and ignores typing targets, composition and already handled events.
- **Overlap:** a new `windowPanesExclusive` helper in `window-pane-exclusivity` decides whether the open Actions and Window Options panes still fit the body width. When they do not, opening one closes the other. Language-agnostic cases are in `fit.cases.json` with `fit.schema.json`.
- **Tests:** `fit.test.ts` (6 passed) and the Window component tests (21 passed, including takes turns at 640, keeps both at 1200, and Escape closes the last-opened pane). The Rust label tests are in the layout editor `cases.rs`.

### Test runner notes
- `repo test-file` refused with "Uncaptured implementation import", so the TS tests ran with native vitest.
- ui-react `owned-locale-detector-retirement` still shows 4 failures in files I did not touch (icon `data-icon-kind`, ContextMenu title chip, Panel `overflow-visible`, chrome-hosted top-right trailing space).

### Defect 1 Root Cause and Fix (camera never frames)
- **Root cause:** `LayoutRenderWork::take_tree` (`⚙️engine/🖼️render-work/🦀️.rs`) rebuilt the published scene with `Canvas2dScene::base(camera, layers)`. That dropped `framing`, so every Blueprint and Preview window (both render through the retained work) published a scene with no framing. The host never saw a request. Zoom to Page and Zoom to Selection wrote the config correctly, but it never reached the wire. The non-work `render()` path did carry it, which is why only the retained path was broken.
- **Fix, framing carried:** `CanvasRenderInput` and `LayoutRenderWork` now hold `framing: Option<Canvas2dFraming>`. A new `take_scene()` publishes it, and `take_tree` is built on it. `CanvasWindow` carries the window's `LayoutFraming`, and `prepare_render_work` passes it through.
- **Fix, first open and page change:** `zoom::window_framing(doc, page_id, framing)` returns the explicit request when its revision is above 0. Otherwise it returns a default request fitting the active page, with the revision derived from the page id. The host therefore frames on first open and refits whenever the page changes.
  - Blueprint `render`, Preview `render` and `prepare_render_work` all use `window_framing`.
  - `setActivePage` also resets the window's framing to the default, so a stale explicit request cannot pin the old page.
- **Display flags:** chrome already travelled in `CanvasRenderInput`. The new test confirms that toggling Margins changes the published layers.
- **Tests:**
  - `canvas::tests::window_framing_and_display_flags_reach_the_published_scene` (commands companion crate) covers the default fit, the zoomToPage revision and bounds, and the Margins layer change.
  - `zoom::tests::window_framing_defaults_to_the_active_page_and_yields_to_an_explicit_request` covers the default framing.
  - The TS host behaviour is unchanged. It already applies framing per revision.

## Footer Popup Clipping

Root cause: `Panel` renders its header through `WindowChrome`, whose cap row is `absolute` at `bottom-0` (or `top-0`) inside a stack that is `overflow-clip`. A content-sized panel with an empty or short body gets a stack height smaller than the header, because absolute children add no height. The header grows past the stack's top edge and is clipped, so it is neither painted nor hit-testable. The chrome-hosted offset (`bottom: calc(-1 * footer-band-height)`) is correct and unchanged.

Fix:
- New `WindowChrome` prop `capReservesHeight`. When set, the stack is a one-cell grid, and the cap row and the body share that cell. The cap row is `relative` and `self-end` (bottom) or `self-start` (top). The stack height is then at least the header height, and the header stays an overlay of the body.
- `Panel` passes `capReservesHeight`, so every anchor (top, bottom, left, right) gets the reservation. `Command` and the other footer panels use the same `Panel` path.
- Windows, panes and docks keep the absolute overlay cap.
- The earlier `PanelGhost` change releases a drag when `pointermove` reports no buttons or the window blurs. It is a correct robustness fix on its own merits, but it is not the cause of this bug. It is kept.

Test: `🖼️Panel/🧪️tests/🧩️component/header-clipping.tsx`. It covers bottom-left, bottom-right and top-left. It asserts that the cap is a child of the clipping grid stack, is in-flow and shares the body cell, and that the tablist sits inside the cap and a click on a tab reaches `onActiveTabPathChange`. jsdom has no layout, so the rect containment is asserted structurally. The coordinator still needs to confirm in the browser that `elementFromPoint` on the Transform tab returns the tab.

## Third Pass (Old Descriptor, Port 59289)
- Transform with a prior selection: switching tools from the footer Tool popup shows the gumball (move axes, rotate ring, scale handles, centre) on the selected frame. The tool switch reaches the canvas.
- **Defect:** gumball drags do nothing, whether on the body, the centre or the red move axis. There is no move, no history entry and no console error. Delegated as "Transform Gumball Drag".
- Synthetic `PointerEvent`s with ids the browser does not know throw in `setPointerCapture` (react-renderer `onPointerDown`). That is expected for fake ids and is not a product defect.
- Command popup: the groups (Layout, App, Appearance, Language, General, Artifact, Document, Transfer, History, Edit) open and their commands are enabled. The popup is narrow, so labels get truncated (`C…`); the labels are readable in the accessibility tree.
- Utilities (Blueprint): only `Pan`. Activating it and dragging pans Blueprint only; Preview stays put, as a window-specific utility should. The gumball hides while Pan is active.
- The inspection node-limit fault still shows (129 > 128 nodes), because this build predates the Rust fix.

## Preview Window Has No Selection Actions
**Finding.** The Preview Actions pane listed Zoom to Page, Zoom to Selection, Clear Selection, Select All, Set Selection Mode and Set Granularity. Preview has no selection, so none of the selection actions may appear there.

**Mechanism (general, schema-first).** A window kind has selection exactly when it declares at least one interaction domain (`WindowKindDefinition.interactions`, "empty = no interactions").
- `window_kind_has_selection` (Rust, `🧭️layout-and-action-resolution`) and its TS twin `windowKindHasSelection` (`🎯️action-bus`).
- `window_kind_actions`, `resolve_window_actions` and `resolveWindowActions` no longer offer the six framework interaction verbs (`interactionSelect`, `interactionHover`, `clearSelection`, `selectAll`, `setSelectionMode`, `setInteractionGranularity`) to a window kind without selection. The native registry `window_action` follows the same rule.
- `AppActionRegistry::window_has_selection` carries the declaration; `apply_interaction_verb` refuses a host-dispatched selection verb addressed to such a window with the coded fault `interaction.window-without-selection` (EN "This window has no selection.", DE "Dieses Fenster hat keine Auswahl.").

**Layout.** `zoomToSelection` is removed from Preview's action refs and `window_refuses` refuses it there (`SELECTION_VERBS`). Preview's context menu already returned no items; the existing law still passes.

**Tests (all passed).**
- `window_selection` (manifest, shared fixture `🧫️fixtures/🎯️window-selection.json`; TS twin in `🎯️window-selection/🟦️.ts`, not run).
- `pane_eligibility`: pass; `app_label_tests`: 64 pass.
- Layout: `the_preview_window_offers_no_selection_action_and_blueprint_keeps_them_all`, `selection_dispatches_addressed_to_the_preview_window_refuse_with_a_coded_fault` (all six verbs refused in Preview, accepted in Blueprint), `the_verb_scope_fixture_...`, `context_menu_on_preview_surface_has_no_editor_entries`.
- `semio-plugin-instance-render selectionless`: the crate compiles (the earlier unresolved `semio_plugin_window_kits` was my own, now removed); the new notice test lives in its tests.

**Not run.** `semio-framework-kernel-history notice` does not compile in its test target: `🧪️framework-notices/🦀️.rs:14` destructures `&(code, en, de)` against by-value tuples (pre-existing). The TS vitest files were not run.

**Risk.** Any other app whose window kinds never declared `interactions` but relied on the framework selection verbs now loses them in the Actions pane and has those dispatches refused when addressed to such a window.
- History panel: the Actions are Undo, Redo, Commit/Checkout Checkpoint, Check In and Create Alternative, plus a Filter (All / Without Mutations / Only Mutations).
  - With only "Load example" as a document mutation, Undo is correctly a no-op.
  - Redo and Checkout Checkpoint render their parameterised `.run` button group at the right (`data-detail-panel-control="fit"`). That is by design. Their row label is truncated ("Checkout Checkp"), the same width issue as the footer popups.
  - The command log also lists UI chrome commands (Switch Panel Tab, Toggle Panel); "Without Mutations" filters to those.

## Footer Popup Width

Root cause: `Panel` (`🖼️Panel/🟦️.tsx`) set the open width to the fixed style `min(<size>px, 45vw)`. `size` is the persisted per-anchor shell state (default 300), so a narrow viewport (about 520 px) gave 234 px whatever the content. The tab strip does not set the width. The tree label classes (`min-w-0 truncate`, flex-1) were fine, but in a box of fixed width they shrink to an ellipsis. Nothing in the layout was content-sized.

Fix (shared component): `panelWidthStyleV1` in `🖼️Panel/📐️panel-fit/🟦️.ts` gives `width: fit-content`, `min-width: min(size, 45vw)` (the previous value becomes the floor) and `max-width: 90vw`. `Panel` spreads it while open. The empty drop zone clears the three properties. The fold logic still uses the requested size.

Limit: a user resize narrower than the content has no visible effect, because the content sets the floor. Widening still works.

Tests: new `🧪️tests/🧩️component/content-width.tsx`. Updated `📐️panel-fold` to assert `min-width`. Panel suite: 5 files, 17 tests pass with vitest (jsdom, temporary config in the ticket folder, since `repo test-file` fails on a capture import refusal in `🏃️process/…/🧭️routing`). jsdom has no layout, so real widths need the browser check.

## Fourth Pass (TS Fixes on Reload, Old Rust Descriptor)
- **Footer popup width:** fixed. The Edit group shows "Cut" and "Copy" with full descriptions, and History shows "Checkout Checkpoint" in full.
- **Remaining:** two footer panels can overlap each other (History and Command). Delegated as "Footer Panel Exclusivity".
- **Transform tool:** fixed end to end in the React host (`layers-session` no longer swallows primary presses under Transform).
  - A click selects a frame, as Select does, and the gumball appears.
  - Dragging the red move axis 85 px moves "Hello layout" 85 px. Preview follows, and History gains one pending change ("Check In (1)"). Undo restores the frame in both windows.
  - Dragging the orange uniform-scale handle scales the frame about 1.25×, and Preview follows.
  - Body drag (`moveBody`, from the `bodies` gumball field) needs the Rust descriptor rebuild before it can be checked.

## Footer Panel Exclusivity

Root cause: the eight anchored app panels each carry an independent `panels[anchor].visible`. The only exclusivity rule was `closePeerRightDockAnchors` (right-docked anchors only), so History (bottom-right) and Command (bottom-middle) opened together. Content-sized panels (`width: fit-content`) made the overlap likelier. Panels also had no Escape handling.

Fix, one shared geometric rule:
- `window-pane-exclusivity/🟦️.ts` gains `spansOverlapV1` (the window-pane rule `windowPanesExclusive` now uses it too), `appPanelEdgeV1`, `appPanelSpanV1`, `appPanelsToCloseV1` and `appPanelEscapeTargetV1`, exported through `@semio-tech/ui-react` (`package.json` export, `framework-exports`, `source`).
- `ShellHost/🪟️panel-exclusivity/🟦️.ts`: `useExclusivePanelDispatchV1` wraps the shell dispatch. A `SET_PANEL_VISIBLE` that opens a panel first emits `SET_PANEL_VISIBLE false` for each same-edge sibling whose measured span overlaps the opening span (last measured width, else requested width capped at 45% of the host). It keeps the open order, and Escape closes the topmost open panel (skipped if another handler already prevented the key). Applies to header and footer anchors alike; non-overlapping panels stay open.
- `shell-core-state` uses the wrapped dispatch, so every open site (footer chips, hotkeys, command palette, reveal helpers) is covered.

Tests (plain vitest with a temp config in the ticket's generated folder; `repo test-file` refused with "Uncaptured implementation import refused" for `🏃️process/.../🧭️routing`): `app-panel.{schema,cases}.json` + `app-panel.test.ts` (with a pixel-sweep oracle), `panel-exclusivity.cases.json` + test; the existing exclusivity, fit, inset and dock-reserve tests still pass (5 files, 40 tests; 1 file, 4 tests).

Not verified: typecheck, browser. Left in place: `closePeerRightDockAnchors` (right-docked anchors, all edges), which is geometry-free.

## Window Selection Follow-ups

Selection-free window kinds (`interactions` empty): see `window-selection-audit.md` for the per-plugin table.

- **Kernel history notice tests.** `framework-notices/🦀️.rs` iterated `FRAMEWORK_FAULT_NOTICE_LABELS` (a by-value array) with the pattern `&(code, en, de)`; it now destructures `(code, en, de)`. The Rust table (113 rows), the fixture (113 rows) and the TS twin agree, including `interaction.window-without-selection`.
- **TS tests.** `repo test-file` and `repo typecheck` abort before running anything with `Uncaptured implementation import refused: ../../../🧭️routing/🟦️.ts` (captured-source import refusal in `🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts`; unrelated to this change). The tests were run directly with vitest and a temporary config: `🎯️window-selection`, `🧲️pane-eligibility`, `🧪️framework-notices` pass (3 files, 12 tests).
- **TS typecheck.** `tsc` over the four touched TS files found one error, in `🧲️pane-eligibility/🟦️.ts` (`(kind: never) =>` in the palette-only helper); the parameter is now inferred. The files are clean afterwards.
- **Audit regressions fixed.**
  - mathematical equation: `math-graph` and `math-geometry` now declare the `equation` domain.
  - bim viewer: `bim-view-plan` declares `bim.element`.
  - norm (15 editors): the checks and outliner windows declare `norm.<variant>` through the new `selectable_window_definition`.
- **Pass counts.** `semio-framework-kernel-history` notice tests: 10 passed, 0 failed (filter `notices`). TS: 12 passed in 3 files. The Rust test runs of the plugin crates touched by the audit (`semio-s-artifact-mathematical-equation-editor`, `semio-s-artifact-bim-model-viewer`, `semio-s-artifact-norm-en1993-editor`, `semio-s-plugin-norm-app-surface`) are queued behind the capacity scheduler (waited over 30 minutes for 4000 MB) through `🗑️generated/run-audit-crates-wsel.sh`; results land in `/private/tmp/claude-501/s/170280765557/scratchpad/wsel/audit-summary.txt`. Delete the runner script once it prints `DONE`.

## Fifth Pass (New Descriptor, Port 52027)
- **Framing on open:** fixed. Both windows open fitted to the page.
  - Blueprint fits edge to edge, under its header pills; Preview has a margin. Delegated as "Canvas Stroke and Fit Insets".
- **Preview Actions:** only "Zoom to Page", plus a "Page 1" label. Preview has no selection actions.
- **Blueprint Actions:** Zoom to Page, Zoom to Selection, Clear Selection, Select All, Set Selection Mode…, Set Granularity….
  - Zoom to Selection and Zoom to Page work and affect Blueprint only.
  - The selection stroke scales with zoom, about 15 px thick at high zoom. Delegated.
- **Window Options (Blueprint):** Page (Page 1), plus the Display toggles Guides, Margins and Inherited frames. The toggles change only the Blueprint rendering.
- **Inspection with 3 frames selected:** renders with no node-limit fault (Selected 3, Pages 2).
  - The top-right panel is fixed at 300 px, its values are clipped, and the "Snap to Baseline" toggle sits outside the panel. Delegated as "Header Panel Width".
- **Footer panel exclusivity:** still not effective. History and Command both stay open and overlap. Escape closes neither, nor a window pane whose tree button has focus. Sent back to the exclusivity agent.
- **Transform body drag:** body rects are present, but a real drag does not move the frames, and the rects end up offset by the drag delta. Sent back to the gumball agent.
- **Mid-edit breakage:** a reload during the Escape agent's edit showed "Render error: registerEscapeSurfaceV1 is not defined".
- **Body drag, after the gumball hit-test fix** (body rect `fill="none"` with `pointerEvents: all`): reloaded and verified. With Transform, dragging the "Hello layout" body moves it by the drag delta, and Preview follows.

### Footer Panel Exclusivity, second pass

Why the first fix did not work in the browser:
- Open path: the footer chip does go through the wrapped dispatch. The overlap decision used an estimate of the opening panel's width (requested size capped at 45% of the host, 280 px), but a content-sized Command panel renders at 512 px, so the estimate saw no overlap with History.
- Escape: the app key handler (`document-transfer-ref`) matches Escape to the `canvasEscape` binding and calls `preventDefault()` before the pane and panel handlers run; both skipped a key that was already `defaultPrevented`. A focused tree-label button inside the pane is just a case where the key routes to the window.

Fix:
- `ShellHost/🪟️panel-exclusivity`: after the panels commit, a layout effect measures the real `[data-slot="panel"]` widths and closes overlapping siblings of every newly opened panel (the open-time estimate stays as the first guess).
- One Escape arbiter (`registerEscapeSurfaceV1` in `window-pane-exclusivity`): a capture-phase document listener tries surfaces by rank (window pane, then app panel); an open popover (`[data-popover-boundary]`) keeps its own Escape; inputs (inline edits) are skipped by the pane. Window panes and app panels both register with it.

Tests: `app-panel.test.ts` (now with a `polygon-clipping` oracle next to the pixel-sweep one), `escape-surface.test.ts`, `footer-open.test.tsx` (real Panel chips, content-sized widths, Escape with a global preventing listener), and two Window component tests for Escape with focus inside a pane.
- **Footer exclusivity and Escape, second pass:** reloaded and verified.
  - Opening Command closes the overlapping History panel.
  - Escape closes the Command popup.
  - With focus on a tree button inside the Blueprint Actions pane, Escape closes the pane.

## Header Panel Width

Root causes (found by reading; the browser was not used):
- **The top-right panel is already content-sized.** `Panel` applies `panelWidthStyleV1` to every open anchor, header and footer alike, and the chrome-hosted trailing clear only overrides `max-width` (`calc(100% - 88px)`, the navbar trailing-end clearance). The computed `width: 300px; min-width: 300px` is the used value: `min-width` resolves `min(300px, 45vw)` to 300 px, and `fit-content` collapsed onto that floor because the tree's intrinsic width was never larger.
- **The tree's value column was a fixed-width track.** A tree row used `minmax(0, 1fr) var(--tree-value-column)`, so the value column never grew with its content and contributed no intrinsic width. Panel width therefore could not grow either. A plain string value had no truncation and no tooltip, and the control cell did not clip, so wide values and `fit` controls (the Snap to Baseline toggle) spilled out of the cell and past the panel edge.

Fix (shared components):
- `Tree/🎨️chrome`: the value track is `minmax(min(var(--tree-value-column), 60%), max-content)`. The token width is a floor, content widens it, and the label keeps at least 40 percent. The control cell is `max-w-full overflow-x-clip`, so nothing renders outside the row.
- `Tree/🪢️views`: a string or number control value is wrapped in `tree-value-text` with `truncate min-w-0` and a `title` carrying the full text.
- Updated the pinned grid template in `tree-helpers-2`.

Tests: `Panel/🧪️tests/🧩️component/content-width.tsx` (top-left, top-middle and top-right, for chrome and panel hosts) and `Tree/🧪️tests/🧩️component/🟦️.tsx` ("Tree value column": content-sized track, truncated value with tooltip, clipped controls). jsdom has no layout, so the geometry is asserted through styles and classes. The coordinator still needs to confirm in the browser that the Inspection panel widens to its content and that Snap to Baseline sits inside it.
- Results: content-width 8 passed, Tree component 82 passed. `tree-helpers-2` has no runner rule in `repo test-file`, so its updated pin is unrun.

Second pass (browser: the Inspection panel was unchanged):
- The Inspection rows are label-plus-description leaves (`tree-description` span in a `treeHeaderMainClassName` flex), not property-grid rows, so the first fix never reached them. The 300 px was legitimate: the content fits, but the row content had no trailing padding, so the value sat flush against the edge.
- One shared `TreeValueText` (`Tree/🎨️chrome`) now renders both the description and a string or number data-view control. It is `shrink-0 max-w-[60%] truncate` and carries a `title` tooltip, so it contributes its full width up to the cap, and the label shrinks first.
- `TreeAlignedRow` gives every row's content cell `padding-inline-end: spacingDouble`, the same gap as the leading gutter-to-content gap, so a value or control is never flush with the edge.
- Tests added in "Tree value column": the shared value text for both paths, and the trailing padding. Tree component tests: 84 passed; content-width: 8 passed.
- **Inspection, second pass:** reloaded and verified.
  - Values have trailing padding, and "layout.layout" and "page-1" show in full.
  - The Snap to Baseline toggle sits inside the panel with padding.
  - Minor remainder: the panel stays at its 300 px floor, so a long label next to a control truncates ("Snap to Baselin"). Labels shrink before the panel would widen.

## Canvas Stroke and Fit Insets

Not verified in the browser (verified there by the dev). Unit and fixture tests only.

### Defect 1 Root Cause (selection outline scales with zoom)
- The layout editor emitted selection (blue `2.0`, own-stroke `2.5`), hover (`1.5`/`1.75`), guide (`1.0`) and drop-preview (`2.0`) strokes as plain document-unit widths (`canvas-layers` `append_piece_layers`, `PageBackdropRow`, `drop-preview`).
- The Canvas2dHost `drawSceneNode` set `ctx.lineWidth = stroke.width` under the camera transform, so a width of 2 at zoom 7.5 painted 15 px. No non-scaling flag existed in the layer wire, in the React host or in the wgpu host.

### Defect 1 Fix (`stroke.screenSpace`)
- **Wire flag:** `CanvasSceneNode.stroke.screenSpace?: boolean` (TS, `🎨️paint/🟦️.ts`) and `CanvasStrokeJson.screen_space` (wgpu wire `✍️editor-ink-gumball-and-canvas-layer-wire`). Width, dash and dash offset are CSS px.
- **React host:** `drawSceneNode(ctx, layer, images, pixelRatio)` divides width, dash and dash offset by `√|det|` of the current matrix over the pixel ratio. `JsonLayersCanvasSession` passes `dpr`. Document strokes are unchanged.
- **wgpu host:** `StrokeGeometry::screen_space(&map)` (`🎨️paint/🦀️.rs`) divides by `map.line_scale()`; the scene-node painter applies it when the flag is set.
- **Layout editor:** new `screen_space_stroke` and `chrome_layer` in `canvas-layers`. The selected or hovered rect (with or without an own stroke, Blueprint), the guide rows (`as_value` and the streaming `write_json`) and both drop-preview emitters are screen-constant. Frame borders and drawing strokes keep their document width. An emphasised own-stroke frame (hover 1.75, selected 2.5) is chrome emphasis and is screen-constant too.
- **Schema-first note:** the canvas layer record has no JSON schema file; the TS type and the Rust wire struct are the twins. The shared language-agnostic fixture is `🧪️tests/🧫️fixtures/🎨️paint/🔣️.json` key `screenSpace`.

### Defect 2 Root Cause (Blueprint fit ignores the chrome)
- `window_framing` (layout `🔭️zoom`) is shared by Blueprint and Preview: bounds are the page, padding is `CONTENT_FIT_PADDING_PX` (24). It is identical for both windows.
- The host `fitCanvasFrame` centred the bounds in the whole viewport with only that symmetric padding. The Window chrome (Actions, Search and Window Options pills at the top, Utilities at the bottom) floats over the body as absolute overlays (`window-body`), so a 24 px pad is smaller than the 28 px chip row and the page top slid under the pills. The framing never learned about the chrome.
- Best-fit explanation for the Preview difference (not browser-confirmed): both windows run the same fit, but only the Blueprint window carries the full top pill row over the page's tight edge; the Preview shows a margin because its content rect is not the limiting axis. Both now use the same insets rule.

### Defect 2 Fix (host-computed insets)
- `fitCanvasFrame(request, w, h, insets)` and the Rust twin `Canvas2dFraming::fit_inset` fit inside `viewport - insets - padding` and centre the bounds in that content rect. Negative, non-finite or viewport-covering insets are ignored. New `Canvas2dFrameInsets` (TS, Rust, re-exported from `semio-plugin`).
- `measureWindowChromeInsets(element)` in `🛟️chrome-safe-area` reads the chip rows (`data-window-frame-chip`, `data-dock` top/bottom, plus the folded quick-actions row) of the element's nearest `window-body`. Only each pane's own chip row counts, so an open pane or a nested pane does not shrink the fit. The pure core is `windowChromeInsets`. Exported through `@semio-tech/ui-react`.
- `JsonLayersCanvasSession` takes `readInsets`; `Canvas2dHost` passes `measureWindowChromeInsets(container)`. Every app on the host gets it; the layout editor needed no change in `window_framing`.
- Insets are read when the fit runs (open, new framing revision, canvas resize). A chrome change alone does not refit.

### Tests
- Rust layout: `selection_hover_and_guide_strokes_are_screen_constant_while_document_strokes_keep_their_width` (canvas unit) asserts the selection, hover and guide layers carry `screenSpace` and a document frame stroke does not.
- Host stroke: `🧪️tests/🎨️paint/🟦️.ts` "keeps the screen-space stroke 2 px wide at zoom 0.5, 2, 8 and pixel ratio 2" (width and dash, Three.js `SVGLoader` stroke builder as oracle) and a negative control; Rust twin `screen_space_strokes_keep_their_pixel_width_at_every_zoom` on the same fixture.
- Fit: `canvas_framing_insets_shared_fixtures` (Rust) and `frames <case> inside the chrome insets` (TS, Three orthographic projection: page corners inside the padded content rect) on the new `insetCases` in the framing fixture. `🔭️zoom/🧪️tests/🔬️unit/🔣️.json` `safeFitCases` drives `the_default_fit_keeps_the_page_inside_the_chrome_content_rect_of_every_window` (Rust, Blueprint, Preview and a wide Blueprint) and a `gl-matrix` oracle case.
- Chrome measure: `🛟️chrome-panel-safe-area` `.ts` (Three `Box2` oracle, fixture `🧫️fixtures/🛟️window-chrome-insets`) and `.tsx` (DOM walk).

## Transform Gumball Drag

**Defect.** Under Transform, a click did not select a frame and a drag on the frame body did nothing. No console errors.

**Root causes (React host, `📐️Canvas2dHost`).**
- `JsonLayersCanvasSession.pointerDown` returned early for every non-middle press under the `transform` utility, so no `canvasPointerDown/Up` ever reached the app: no click-select. The wgpu twin did the same (`pointer_button_into` returned `Some(true)` on a miss).
- The gumball only covered its handles, so there was no body to grab. The app now emits `bodies` (the selected frames' layer-space rectangles, live preview applied) in the `meta:gumball` layer (`🧬️schema/🔣️gumball-meta`); a press inside one and on no handle opens the new `moveBody` gesture (translate along both axes, gated by the "Move axes" toggle, streamed and committed through the same `streamTranslateSelection` / `translateSelection` verbs).
- First browser pass of the body rect failed: it was `fill="transparent"` with a class-based `pointer-events: auto`, which is not hit-testable (`elementFromPoint` returned the canvas, the press panned the camera). Fixed with `fill="none"` and `style={{ pointerEvents: "all" }}`; confirmed in the browser (body drag moves "Hello layout", Preview follows).
- Handle drags (axis, scale, ring) were not broken in the app command route: the host-shaped test below decodes and commits the exact overlay args.

**wgpu parity.** `GumballHandle::MoveBody`, `bodies` parsing, body hit test and ghost; a press on a miss now reaches the canvas (click-select). The pinning test in `🎞️Scenes/🧪️tests/🔬️wgpu-canvas2d` now asserts `canvasPointerDown`/`canvasPointerUp` for a miss and a new body-drag test asserts stream (30, 10) and commit (40, 15) with no document gesture.

**Tests.**
- Rust `host_gumball_gestures_move_the_document_in_one_row_each` (editor unit tests, corpus `🧪️tests/🔬️unit/host-gumball-gestures.json`: x, y, body, rotate, scale): passed. Host args (`dz`, `surfaceId`) decode through `command_from_action`; stream ticks leave the document untouched; the commit moves it. The one-row/undo law is in `transform-tool-transactions` (`host_gumball_gestures_commit_one_row_and_one_undo_restores`), a package that did not compile on the shared tree at the time (62 errors in code outside this change).
- Rust `canvas_layers_arms_a_world_gumball_for_the_selection` (commands companion): passed, now also asserts `bodies`.
- Rust wgpu host `gumball` tests: 3 passed, including `the_shared_body_corpus_grabs_and_moves_exactly_as_react_does`.
- Not run: the wgpu Scenes tests (pinning and body drag) in `semio-renderer-wgpu-scene-ink-tests`, blocked by the `semio-renderer-wgpu-shell-actions` compile break.
- TS (vitest, native, jsdom config): `🧪️gumball-body` (schema, hit tests, gl-matrix net offset), `🧪️gumball-dispatch` (existing corpus), `🧱️gumball-body-overlay` (pointerdown/move/up on the rect dispatch stream + commit; rect `pointer-events: all` and below every knob). Stacking against the canvas is not testable in jsdom; verified in the browser.

### Results
- **Passed (`repo test-file`):** Canvas2dHost `🎨️paint` (19 tests, 5 new), `📷️canvas-framing` (23 tests incl. 4 inset cases and the session insets test), `🛟️chrome-panel-safe-area` `.ts` (11, 6 new) and `.tsx` (3, 1 new).
- **Not run (Rust):** the native cargo runs queued for about 40 minutes and then blocked on the capacity tool's disk watermark (`/` at 3.3 GiB free, hard watermark 4 GiB; the shared `rl-b` build dir is 45 GB). I stopped my own runs. The Rust edits parse (`rustfmt`) but are uncompiled. Package and filters to run:
  - root `Cargo.toml`: `semio-renderer-wgpu-canvas2d-paint screen_space`, `semio-ui-scene canvas_framing`, plus a compile of `semio-renderer-wgpu-scene-canvas2d` and `semio-renderer-wgpu-scene-state`.
  - layout `Cargo.toml`: `semio-s-artifact-layout-layout-engine blueprint_emits_one_funded_page_row`, `semio-s-artifact-layout-layout-editor-commands-tests` with `screen_constant`, `the_default_fit_keeps` and `chrome_strokes`.
- The `🔭️zoom` `gl-matrix` oracle case (`bun test`) was not run.

## Sixth Pass: Stroke and Fit on the Rebuilt Descriptor (2026-12-07 15:58, port 58940)
- **Blueprint fit.** On open, the page sits below the Actions and Window Options pill row (page top at y 83 against pills ending at about 62) and above the Utilities pill. It no longer slides under the chrome. Actions → Zoom to Page refits into the same safe rect.
- **Selection stroke.** I selected "Hello layout" in Blueprint and sampled the canvas pixels: the median edge run is 3 px (a 2 px stroke plus anti-aliasing). After zooming about 2.6× (the frame grew from 74 to about 190 px), the run is still 3 px. The emphasis stroke is now constant on screen.
- **Preview** is unchanged: no selection chrome, and the page is framed with a margin.
- **Accessibility check.** Action rows are `button` elements whose text content is the label ("Zoom to Page"). The description is a `title` on an inner span, so the accessible name is the label. No defect.

# 🎬️ Stage agent report (Get Cad Working End to End)

## Log
- 03:29 started `stage-build-chain.sh` (4 extension wasm, then hub wasm) through `native-wasm-build.sh`/admit.sh; heavy slot held by another agent (suites), waiting. Log: `🗑️generated/stage-build.log`.
- `journey-kit.ts`: every step verdict now records the transient notices seen (`evidence.notices`, from `recordNotices`, installed in `boot`), so refusal codes/causes are in the journey JSON.
- Gumball analysis (static, from duplicate-drag.md): pointer path is World3dHost `worldGumballStep` -> `dispatchSettled("translateSelection")`, not cad canvas `onTransformGumballCommit` (REPL path only). Translate commit refusal text expected: "existing child edit requires its retained original command authority" (cad Rust, owner suites). To be confirmed in browser.
- 04:42 heavy lock won; 'repo capacity run' has waited ~35 min for 6144 MB (spare 1.4-3.5 GB; a 5.4 GB bun of another session holds memory). Still on extension 1 of 4.
- 04:58 aec-building ext wasm compiled (14m38s) but the export step died: `admit.sh` was edited by a peer mid-run (sh reads scripts incrementally: syntax error line 30). Copied the cargo output by hand into `🗑️generated/native-wasm`. Hub build (chain) started right after; spatial-shape, structure, energy still to build (separate chain `stage-build-chain2.sh`) after the hub.
- 06:25 coordinator: hub wait was cancelled (capacity.wait-cancelled); reduced grants via `WASM_MB` (native-wasm-build.sh), chain restarted: hub (4400 MB) first, then spatial-shape/structure/energy (3800 MB, `stage-build-chain2.sh`). Hub peak to be measured from `/Users/ueli/t/cad-bin/admit.jsonl`.
- 07:13 hub rebuilt (315289721 bytes, grant 4400 MB, no warden refusal).
- 07:33 chain2 (3 extension rebuilds) cancelled while queued behind other heavy runs; staging with new hub + new aec-building ext + 23:38 spatial/structure/energy ext wasm (source of those 3 differs little; rebuild later).
- 07:53 staged and serving hub 17d9ca88...

## Run 08:00-08:17 on hub 17d9ca884f59 (built 07:13, 315289721 bytes, grant 4400 MB, real peak 4512 MB, no warden refusal; aec-building ext rebuilt 04:56; spatial/structure/energy ext = 23:38 wasm). Staged at 07:53; all four extension install folders carry `🔣️.json` (404 gone; journey boot step has no http faults).
| Journey | en | de |
|---|---|---|
| surfaces (cad-journey) | 6/6 PASS | 6/6 PASS |
| editing | 0/6 | 0/6 |
| history | journey FAIL (setup addObject) | same |
| io | 6 PASS (export etc.), 6 FAIL (filechooser never fires) | same |
**Product fault P1 (cad editor Rust, owner suites): every child edit is refused.** Add Object notice now carries the cause (notice-cause landed): `interactive-job.worker-continuation: InvariantViolated: Original child read qualification source changed` (also console `undeclared refusal ...`; en+de notice, evidence in `🗑️generated/all-journeys/cad-journey-editing.json`). Tree total stays at base (25 -> 25); duplicate/delete/gumball steps show the same notice and no change. Source of the message: the retained child-edit qualification (`CadAddObjectWork`/`OriginalChildEditorCommandCursor`, `ChildReadSourceCustody`): the child's read source changed between qualification read and emit (likely the member store state advanced, e.g. the framework replay still writing, or a second read cursor).
**Gumball**: handle found by pixel diff (4550 changed px, centre/tip located, en) so the drag does NOT miss; the Position value is unchanged after a 70 px axis drag and no new notice appears beyond the refusal above => the translate commit is refused/no-op (path: World3dHost `worldGumballStep` -> `translateSelection` -> `cad_transform_tool_emit`, unqualified `ChildEmitPreparation` per duplicate-drag.md section B). de run failed earlier (journey fault: the Inspection panel button was not found after the failed add; tab strip state).
**Journey faults** (mine): construct via palette `Wall` (option never visible within 10 s: cmdk list empty after refusals? to recheck once P1 is fixed) and Catalogue (Building canvas tabpanel not found). en duplicate saw base 26 before the copy: the earlier addObject landed late (after 15 s) in en but not in de: timing not proven.
**io**: filechooser step probing in `stage-probe-import.ts`.
- 08:45 descriptors: ran each component's `descriptor_is_fresh` with `SEMIO_DESCRIBE_EMIT_DIR` (script `stage-describe.sh`, native cargo via admit.sh); the test emits the assembled pair before it asserts, so the 4 extension pairs (`🔣️.json` + `🛂️.descriptor.semio`, now with localized en/de labels) were copied over the committed ones in `✏️s/🔌️plugins/📐️cad/🧩️extensions/*/🧩️component/`. Hub pair NOT refreshed yet: native test build of the hub fails in `semio-s-artifact-cad-cad-editor` (E0599 `ISSUE_WORK` not found on `OriginalMediaPickerIntent<T>`, a peer's in-progress edit).
- Import probe (`stage-probe-import.ts`, hub 17d9ca88, en): palette row `editor.loadRawRequest` ("Import CAD File") is offered exactly once, runs, but no filechooser, no notice, no console fault: the `RequestFileOpen` effect is silently dropped (product/host: not the journey; a peer is mid-edit on `CAD_PICKER_STEP_WORK` in `retained-command-tools`, which does not compile yet).
## Open
- Rebuild the other 3 extension wasm (spatial-shape, structure, energy; still the 23:38 builds) and the hub when P1 / picker source lands; rerun `stage-describe.sh` for the hub pair once cad-editor compiles; rerun `run-journeys.sh`.
- Files changed: `journey-kit.ts` (notices in evidence), `native-wasm-build.sh` (`WASM_MB`), new `stage-build-chain.sh`, `stage-build-chain2.sh`, `stage-describe.sh`, `stage-probe-import.ts`; committed pairs of the 4 extensions in `✏️s/🔌️plugins/📐️cad/🧩️extensions/*/🧩️component/`.
- Hub rebuild note: grants 6144 MB wait for hours; peak 4512 MB, `WASM_MB=4400` works.
- 09:48 structure+energy ext rebuild cancelled in queue (hub first for qualify/import); spatial-shape ext rebuilt 09:00.

## 13:05 status (stage)
- Coordinator's first `prio-hub-journeys.sh` run (11:27) ended `hub exit 1` (hub build SIGTERMed, `Terminated: 15` in native-wasm-build.sh) so nothing was rebuilt, 6020 was left DOWN (ERR_CONNECTION_REFUSED), editing journey en/de recorded only the connection refusal (`stage-editing.json` of that run is invalid, not a product verdict).
- 11:31 I restarted `prio-hub-journeys.sh` (pid 37979, out `🗑️generated/prio-hub-journeys2.out`; ends with `prio done`). It got the heavy lock at ~12:27 but `repo capacity` has held the hub build since ~12:30 behind a `graph-plan` job (6.5-8.6 GB) of another session (need 4400 MB, memory not available). Nothing of qualify's `[DEBUG] <field>` suffix has been observed yet; no journey ran on a hub with it.
- Journey fix this round: construct via palette uses the real label `Place Wall` / `Wand platzieren` (`names.*.placeWall`); the earlier "Wall" row never exists in the palette (journey fault, fixed).
- Extension wasm: spatial-shape rebuilt 09:00; structure and energy still the 11-29 23:38 builds (queue starvation); aec-building rebuilt 04:56.
- Next (automatic after `prio done`): read `stage-editing.json`, report causes to qualify; then structure+energy ext, restage, all journeys.
- 14:55 probes (construct/dup) cannot run: Chromium page closes within ~20 s of boot while the coordinator's hub build runs (no crash event; likely memory pressure). Journey fixes: de gumball uses panelNames.de.inspection. structure+energy ext rebuild queued (stage-build-chain4.sh).

## 15:40 status (stage), hub bbeb925f (qualify fix)
- Editing journey on hub bbeb925f (coordinator's direct run 14:41, `stage-editing.json`): Add Object PASS en+de (25 -> 26, no refusal notice, no fault). Duplicate, Delete, gumball translate: silent no-ops (tree unchanged, no notice, no fault) en+de; owner qualify. Palette `Place Wall`/`Wand platzieren` option not visible within 10 s (en+de); Catalogue step cannot find tabpanel `Building`/`Gebäude` canvas: UNRESOLVED, needs the live-DOM probe `stage-probe-construct.ts` (lists palette rows for Wall/Wand, tabpanel names, canvas boxes).
- Journey fix done: de gumball opens the Inspection panel by `panelNames.de.inspection` (Inspektion).
- Probes `stage-probe-construct.ts` and `stage-probe-dup.ts` (console + History panel after Duplicate/Delete) are written and run directly with bun, but every Chromium page closed itself ~20 s after boot (no crash event) while the coordinator's hub build (4.4 GB) ran: probably memory pressure; rerun them once that build ended (`sh -c 'JOURNEY=probe-construct bun stage-probe-construct.ts en de'` from the repo root).
- structure+energy ext rebuild: `stage-build-chain4.sh` queued at 14:55 (log `🗑️generated/stage-build4.log`), still waiting for the heavy slot at 15:40 behind the coordinator's hub build.
- Hub descriptor pair: not refreshed (needs a green cad-editor native test build, then `stage-describe.sh` for the hub only).

## 16:40 (stage)
- Probes now run under a capacity grant: `stage-probes-cap.sh` (repo capacity run --memory=2048 --cpu=2; construct probe en+de, then dup/delete probe en) started 15:42, still `Waiting in the scheduler queue at position 10` at 16:40 (positions drop about one per 10 min). Output: `🗑️generated/stage-probe-construct.log`, `stage-probe-dup.log` (ends with `seq done`), JSON under `🗑️generated/journey/`. Construct verdict (journey vs product) pending that run.
- structure+energy ext wasm: `stage-build4.log`, queued behind the same slot.
- 16:50 construct probe (live DOM, hub bbeb925f): palette query "Wall" lists ONLY `window-action.selectAll|Select All`, "Wand" lists nothing: the construct commands (`Place Wall`, id building.building.placeWall) are NOT palette rows (not a product fault: they live in the Catalogue panel / window actions). The palette construct step is removed from `cad-journey-editing.ts` (journey fault). The Catalogue step failed only because the failed palette attempt left the modal dialog open (aria-hidden page, tabpanel unfindable): the construct helper now presses Escape first. Tabpanel names resolve through `mode-dock-tab-*` labels; the four canvases are 900x550.
- 18:17 energy ext rebuild cancelled (queued 3 h); structure rebuilt 16:xx, energy stays the 23:38 wasm. stage-all.sh now restages and runs the 4 journeys under capacity grants.
- 18:40 per coordinator: palette construct step restored (Building canvas clicked first, then palette 'Place Wall'); stage-all.sh now = restage + ONE capacity run (2560 MB) of run-journeys.sh; energy ext rebuild requeued (stage-build5.log).
- 18:52 waiting: stage-all.sh (queue position 10, then one 2560 MB run of all four journeys en+de; results in 🗑️generated/all-journeys/, summary ends with done) and stage-build5.sh energy ext (stage-build5.log).

## 20:30 journeys on hub bbeb925f (fresh, one capacity run, all four journeys en+de; `🗑️generated/all-journeys/*.json`)
| Journey | en | de |
|---|---|---|
| surfaces | 6/6 PASS | 6/6 PASS |
| editing | addObject PASS; gumball, duplicate, delete, construct palette, construct Catalogue FAIL | same (de gumball: Utilities button `Werkzeuge` not found, see below) |
| history | undo/redo keyboard + palette PASS (3/4); undo reverts a gumball move FAIL | same |
| io | open example + 3 saves + export + palette-row PASS (6/12); all 6 imports FAIL | same |
**Product fault P2 (cad editor, `🪟️windows/🎚️config/🦀️.rs` `addressed_for_pane`)**: gumball/construct/window-config commands arrive with `pane = 'window:cad-play-building'` (a window id); the function matched only the surface id suffix after `/`, so every such command is refused `cad.window.pane-unknown: 'window:cad-play-<pane>' names no CAD pane` (evidence: editing Catalogue step faults, history gumball step notice `app.message`, en+de). FIX APPLIED (source, uncompiled): the suffix now strips the `window:cad-play-` prefix first. Needs hub rebuild to verify. This is very likely also why the gumball translate and the palette `Place Wall` rows (window-scoped) do nothing.
**Product fault P3 (cad-io `🛡️import-admission/🦀️.rs:103`)**: `plugin.guest-panic: attempt to multiply with overflow`: the STL sniff computed `84 + 50 * triangles` in usize (wasm32) from the untrusted 32-bit count, so STEP/DWG/junk/oversize picks panic the plugin (en+de) and the OBJ/STEP imports end as `shell.documentTransfer.import-failed` ("could not be opened as a document"). FIX APPLIED (source, uncompiled): u64 arithmetic. The filechooser now opens (the earlier "no chooser" fault is gone; later steps wait for a chooser after the panic killed the plugin).
**Open**: OBJ import-failed notice (`shell.documentTransfer.import-failed`) is the shell's document route, not `importCadFile`: check after P3 whether the picked file reaches `CadPickedImportWork` (import agent). Duplicate/Delete: still silent no-ops (no refusal notice, no fault) with Add Object working: qualify.
**Energy ext rebuilt** (stage-build5 exit 0). Descriptor pair of the hub still unrefreshed.

## 21:00 (stage) follow-ups
- P2 reworked without string hacks: `cad_pane_of_window(view, window_id)` (new, shared with `cad_pane_from_view`) resolves any open window instance through its kind; `addressed_for_pane` uses it when `pane` is an open window id, else the surface-id suffix. File `🪟️windows/🎚️config/🦀️.rs`. Test `pane_addressed_by_open_window_instance_id_resolves` (view-model unit tests). NOT compiled or run (heavy slot queue).
- P3 test: `sniff_never_overflows_on_a_huge_triangle_count` (cad-io unit tests; STL size check in u64). NOT run.
- de gumball `Werkzeuge` locator: the window-chrome menu button in German is "Hilfsmittel" (context-menu organizer vocabulary `("utilities", true) => "Hilfsmittel"`), "Werkzeuge" is only the marketplace/panel vocab. `names.de.utilities` changed to "Hilfsmittel" (to be confirmed by the next de run).

## 00:15 iteration on hub with canonical `cad_pane_of_window` (all four journeys en+de; `🗑️generated/all-journeys/*.json`)
- surfaces PASS 12/12 (en+de). editing: addObject PASS; gumball, duplicate, delete, construct (palette+Catalogue) FAIL (en+de). history: keyboard undo/redo + palette undo/redo PASS; gumball-undo FAIL. io: summary pending.
- de gumball now reaches the drag (the `Hilfsmittel` locator was right); position still unchanged.
- P2 NOT fixed by my first rework: notices still `cad.window.pane-unknown: 'window:cad-play-building' names no CAD pane` (also `window:cad-play-energy`/`-shape` on undo-by-keyboard steps). Cause: the host's surface id is `window:<instance id>` (journey harness builds `window:${data-window-id}`), my lookup compared the whole `window:...` string with the instance id. FIX #2 applied (source): `addressed_for_pane` strips the surface scheme `window:` and then resolves the instance (`cad_pane_of_window`); test updated to `window:building-right`. Needs one more hub rebuild.
- Temporary debug lines `[TRACE-SEL] begin_keyed ...` (reactor `event-dispatch/🦀️.rs:208/221`, cfg wasm32 eprintln, someone's) arrive as console errors on every step, so journey `faults` lists are full of them: they are not product faults; they hide real faults in the first 6 entries (I list only non-TRACE ones).
- Palette `Place Wall` still absent (window-scoped actions likely depend on P2).
- io on this hub: en 9/12 PASS: P3 verified in the browser (DWG, oversize and cancelled picks pass, no `plugin.guest-panic`, no overflow). Still FAIL: OBJ, STEP and junk picks end with `shell.documentTransfer.import-failed` ("tetra.obj could not be opened as a document"): the picked file is handled by the shell's DOCUMENT import (artifact import), not by cad's `importCadFile` import action: the `loadRawRequest` row's `RequestFileOpen{import_action:"importCadFile"}` is not what receives the file for these cases (product, owner import). de io: journey failed at the first panel click `Dokument` (timeout 20 s, page not ready: not analysed, likely load timing under the capacity queue).

## 00:40 answers to the coordinator
1. The 00:16 hub was built from rework #1 (lookup of the whole `window:cad-play-building` string against instance ids): that cannot match. Fix #2 (strip the surface scheme `window:`, then resolve the instance; window kind id and instance id are both `cad-play-building` for the singleton) was applied after that build: the next hub rebuild carries it. Test `pane_addressed_by_open_window_instance_id_resolves` now includes the exact browser id `window:cad-play-building` invoked from window `cad-play-building` (kind `building::WINDOW_KIND_ID`); not run natively (heavy queue).
2. de io `Dokument`: the same call passes in the de editing, history and surfaces journeys of the same run (`openPanel(panelNames.de.artifact)`), so the tab name is right; the io failure is the 20 s click timeout right after the first run in that browser context under capacity-queue load. `openPanel` now waits 60 s. Not reproduced.
- 02:50 cancelled my queued native regression tests (stage-native-tests.sh) because they held the capacity reservation ahead of the coordinator's hub build; rerun after the iteration.

## 05:55 iteration on hub exported 05:25 (carries the `window:` fix; all four journeys en+de, JSON 05:28-05:46)
| Journey | en | de |
|---|---|---|
| surfaces | 6/6 | 6/6 |
| editing | addObject PASS; gumball, duplicate, delete, construct palette, construct Catalogue FAIL | same |
| history | keyboard/palette undo-redo PASS (3/4); gumball-undo FAIL | same |
| io | 6/12 (open example, 3 saves, export, palette row); all 6 imports FAIL | same, 6/12 |
- P2 verified in the browser: `cad.window.pane-unknown` is GONE (no `app.message` notice in any editing/history step). But the commands still have no effect: gumball translate, duplicate, delete, Catalogue construct (no object committed, step text empty, idle/started "") end silently: no notice, no fault. So the commands are now accepted and either emit nothing or the emit is not applied (owner qualify/child-edit lane; next probe: History panel after Duplicate = `stage-probe-dup.ts`, never run because of the queue).
- Palette `Place Wall`/`Wand platzieren` still not offered with the Building canvas focused: product (window-scoped action rows are not contributed to the palette), owner cad editor/interaction.
- NEW io fault (import agent / framework): after the first picked file (OBJ) the shell logs `shell.documentTransfer.import-failed cad#1: Original media transfer and retirement failed AggregateError ... at sendOriginalMedia` plus actor `original-turn.semantic original-turn: admission birth changed its original Work or Source`; every later pick then dies with `original-turn.native-return-refused: authority (invariant-violated): original-turn: admission birth changed its original Work or Source` (no filechooser event any more). So P3 (STL overflow panic) is fixed but the picked-media original-turn admission is broken (the changed-Work/Source check). DWG/oversize/cancel that passed on the previous hub fail now because of this cascade (regression from the latest original-turn/media change).
- Native regression tests re-queued (`stage-native-tests.sh`, logs `stage-native-pane.log`, `stage-native-sniff.log`).

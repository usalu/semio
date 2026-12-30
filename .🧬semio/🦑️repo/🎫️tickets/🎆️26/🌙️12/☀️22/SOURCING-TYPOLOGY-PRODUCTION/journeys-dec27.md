# 🧭️ Browser journeys, 27 December (agent `journeys`)

Site: http://127.0.0.1:6391/ (build of 26 Dec 17:01). `DIRECT=1`, `LANGS="en de"`, run through `journeys/run.ts`. Logs and screenshots: `🗑️generated/journeys/<name>/`.

## Results

## Round 1: build of 26 Dec (6391)
Stale expected data: the 27 Dec rollback had reverted `journey-kit.ts` and `📦️expected-stock.json` (restored / merged by the coordinator). `demo-stock.ts` now reads `SOURCING_TREE`; `sourcing-journey.ts` opens "More filters" with `showModules` instead of toggling it closed.
controls 1 fail (de slider undo: pool row kept the dragged length 14600 mm while Details showed 6000 mm), selection pass, switching 1 fail per language, journey 1 fail per language (journey error, fixed), editing 1 fail per language (Grid shift+ctrl drag), history 1 fail (de second context: guest panic). Run cut off before surfaces.

## Round 2: build S26 (6393)

### Curated window: exports and material totals below the fold (high, product)
`🗑️generated/journeys/probe/{en-1600,de-1280}-curated.png`: at 1600x1000 the CSV / Parts list / 3D buttons sit at y=1065 (viewport 1000), at 1280x800 at y=929 (viewport 800); at 1280x800 not even the total shows. Cause: `✏️edit/🪟️windows/🧺️curated/🦀️.rs` `with_total` stacks table, total, material lines, buttons. Fixed in S26 (buttons, total, materials as one wrapping row, then the table; law `the_exports_and_the_total_stand_above_the_table`). Rust, not compiled.

### Parts list HTML
Downloads in about 1 s, renders well in both languages (`probe/*-parts*.png`). Module name was repeated in the typology line: fixed in S26 (`🧬️schema/🔁️transfer/🧾️parts-list/🦀️.rs` `describe`), not compiled. Cosmetic, left: a fastener material reads "0 m³ · 1.1 kg".

### switching (journey error, fixed; open: hang after it)
Step "leaving a running restock through the picker": 30 rows, then 282 five seconds after reopening Demo (`switching/switching-en-4.png`, "Document load ... 2538 of 2541"). The restock is now an edit kept with the Demo document, and reopening Demo replays it; the journey still assumed the old load-replacing restock. `journey-switching.ts` now waits for the replay and accepts 30 or 282. The following step failed because of the same replay: banner `has not answered "Hover" for 30 s` while the last 3 units of 2541 were still replaying (watch; to be probed).

### journey
All steps pass (en, de).

### State when the 6393 run was stopped (28 Dec 03:22, coordinator: memory for a new build)

| Journey | en | de | Open |
|---|---|---|---|
| controls (30/32) | slider undo FAIL | pass | D1 |
| selection (20/20) | pass | pass | |
| switching (8/12) | 2 fail | 2 fail | journey fixed after this run, not rerun; D2 |
| journey (34/34) | pass | pass | |
| editing (43/53) | Grid marquee FAIL | marquee FAIL; 7 steps after Curate not run (my kill closed the browser) | D3 |
| history, surfaces, typologies, representations, images, unknown, persistence, transfer | not run on 6393 | not run | |

Surfaces, typologies, images and transfer did not complete on 6391 either (round 1 was cut off).

### Open product findings

| Id | Severity | Finding | Evidence | Cause | Fixed |
|---|---|---|---|---|---|
| P1 | high | Curated: CSV, Parts list, 3D and (1280x800) the total are below the fold | `probe/*-curated.png` | `🧺️curated/🦀️.rs` `with_total` order | S26, Rust, not compiled |
| P2 | low | Parts list repeats the module in the typology line | `probe/*-parts.png` | `🧾️parts-list/🦀️.rs` `describe` | S26, Rust, not compiled |
| D1 | high | Ctrl+Z after a length slider drag: nothing undone within 30 s (6393 en: Details and pool keep 14.6 m); on 6391 de Details showed 6 m but the pool row kept 14600 mm | `controls/controls-en-2.png` | not root-caused; not the catalog wait of `undo-speed-dec27.md` (value edits keep `catalog`) | no |
| D2 | medium | After restock, switching to No example and back to Demo: `has not answered "Hover" for 30 s`, load shows 2538 of 2541, a row click opens no Details | `switching/switching-en-4.png` | not root-caused | no |
| D3 | medium | Grid: a Shift+Ctrl/Cmd rectangle is sometimes ignored (round 1 "add the unselected kind", round 2 "clear every selected kind"; both languages) | `editing/editing-en-8.png` | not root-caused (`World3dHost` `finalizeMarqueeSelection` read, no fault found) | no |
| D4 | medium | 6391 only, de: second browser context step, guest panic `retained source original authority is closing or transferred`, app restarted | round 1 `history` | not root-caused | no; history not rerun on 6393 |

### Edited
- S26 (uncompiled): `✏️editor/🎭️modes/✏️edit/🪟️windows/🧺️curated/🦀️.rs` and its unit test; `🧬️schema/🔁️transfer/🧾️parts-list/🦀️.rs`. No TypeScript product change.
- Ticket journeys: `demo-stock.ts` (`SOURCING_TREE`), `sourcing-journey.ts` (More filters), `journey-switching.ts` (restock kept with the example).
- Restored from BASE: 09/01 `SOURCING-END-TO-END/journey-kit.ts`.

### Next run
`cd journeys && SOURCING_TREE=/Users/ueli/t/s26 DIRECT=1 SOURCING_URL=<new> LANGS="en de" bun run.ts`. Start with history surfaces typologies images transfer representations unknown persistence, then switching and editing; probe D1-D3.

## Round 3: build of 28 Dec (6394)

### history: en 15/30, de 15/30 (journey error, fixed, rerun pending)
All 15 failures per language look for object ids in history rows; the rows now name the object (`Curation "CLT 160, 5 layers, surface spline"`), which is the intended new text. `journey-history.ts` matches names. No faults in any step; the second-context step (D4) passed in German.

### surfaces: en 28/44, de 28/44
| Failing steps | Verdict |
|---|---|
| boot, focus/close, three role switches (window order), default layout | journey: Grid now precedes Details, new two-column layout; fixed |
| viewer table rows, language switch rows | journey: rows are virtualised since the step leaves the page 1100 px high; fixed (3600) |
| viewer Curated table is named "Table" | product: `pictured_table` hard-codes it; fixed in S26 (`🖼️picture/🧾️rows/🦀️.rs`, viewer curated window and test), Rust, not compiled |
| Increase does nothing within 10 s after keyboard Restock, palette does not open, Escape, split handle | to probe: a geometry job ("Working, completed units 2215") runs after restock (D5) |
| grid GLB step (30 s), viewer search clear (de), viewer Copy | open, to rerun after the fixes |

### typologies: en 57/63, de 57/63 (journey error, fixed, rerun pending)
Concrete slabs, wood walls and concrete walls show the length in m since the unit change; the journey typed millimetres and was rightly refused ("Enter a value from 0.5 m to 16 m"). Cases now in m.

### representations en/de pass, unknown pass; images 2 fails per language
- caption: journey error. The caption is a multiline field that commits when left; the journey pressed Enter. `ui.ts` `type` now presses Tab on a textarea.
- "camera takes the current view" (high, product): the button stays disabled forever. The web shell publishes a camera only to a program that declares `setCamera` as an **action** (`allowsWorld3dCameraSync`); sourcing declared it as a command, so no pose ever arrives. Fixed in S26 `✏️editor/📋️manifest/🦀️.rs` (`action_with` + Chrome audience) with law `the_preview_camera_is_an_action_the_shell_may_publish`. Rust, not compiled.

### persistence pass (en 5/5, de 5/5)
### transfer: en/de 6 fails each, all one journey error (fixed, rerun pending)
The empty-result step clicked `sourcing-pool-empty-clear`, which the product removed on purpose ("one Clear filters is enough", pool unit test); the filter stayed and the five later steps saw an empty pool. `journey-transfer.ts` now clicks `sourcing-filter-clear`.

### P1 follow-up
`transfer/transfer-en-2.png` shows the exports and total on top (fixed), but the material row ran its texts together ("Per materialVeneer: ..."). S26 now writes one line `Per material: a; b; c` (Rust, not compiled).

### D1 (Ctrl+Z after a slider drag): not reproducible on 6394
`journeys/probe-undo-slider-dec28.ts`: two drags of the CLT length slider (6 to 14.6 m), each logged as one history entry, one Ctrl+Z restores 6 m and 1010.6 kg in pool and Details. Controls rerun below.

### D2, switching on 6394 (in agent `settle`'s area, evidence relayed by the coordinator)
Five quick picks can end with 30 rows under "No example"; Restock, No example, Demo ends on "No example" with 282 rows; then a row click opens no Details (`evaluateGeometry` "latest-wins command admission cancelled"). Editing 25/26 per language (only D3).

### D3 narrowed (`journeys/probe-marquee-dec28.ts`, 6394)
The host sends exactly one `interactionSelect` `invertive` with both rows for the clearing rectangle; the app keeps both, in the new order. So the web renderer is right; the fault is where the invertive merge to an empty selection is applied (guest). Not root-caused further.

## Round 4: build of 28 Dec 19:36 (6397)
### controls: en 14/16, de 14/16
- D1 passes in both languages (one Ctrl+Z restores the length); not seen again.
- D6 (high, new on 6397, `settle`'s area, relayed): Cancel of the geometry job stays at "Cancelling" for over 30 s with "The app has not confirmed completion" (`controls/controls-en-7.png`).

### 6397: selection en 9/10 de 10/10, journey 34/34, editing (see table)
selection en: one modified row click did not add the second row (de passed): watch, rerun.

### history (journey fixed): en 24/31, de 24/31 on 6397
- D7 (high, product): a history edit (time travel) kills the app. en: guest panic `original Reactor refusal slot cannot replace an earlier original output` (`⚛️reactor/🔄️turn/🩹️reconcile-drive-and-publication-receipts/🦀️.rs:189`, after a refused publication receipt); de: `InvariantViolated: original publication full receipt is smaller than its already received effects` (same file, ~181), Finish never enables. The following edit steps are blocked by it. Framework, Rust, not fixed.
- D8 (medium): after creating an alternative and switching lines, the IPE row is missing (both languages); not root-caused.

D3 root-caused and fixed by the coordinator in S26 (the guest put the targets back whenever a selection became empty; `picked_selection`), uncompiled. D7 is assigned to another agent (`history-crash-dec28.md`).

### editing on 6397: en 24/26, de 24/26
| Failure | On 6394 |
|---|---|
| Grid marquee clear (D3) | yes; fixed in S26 |
| Stock From Catalogue: "No example" keeps 282 rows (both languages; `evaluateGeometry` latest-wins cancelled) | no, 6394 passed this step; same family as D2 |

### surfaces on 6397: en 39/44, de 39/44
| Failure | Verdict | On 6394 |
|---|---|---|
| focus/close: window order after closing Preview | journey, fixed | yes |
| palette does not open within 10 s after a keyboard Restock while the geometry job runs; then Escape does not close it in time, split handle step cascades (D5, medium; keyboard input waits behind the job) | product, not root-caused | yes |
| viewer Copy: the following click on Editor does not switch within 120 s | product or cascade, not root-caused | no (failed earlier, on virtualised rows) |

The viewer Curated table name fix is in 6397 (passes).

### typologies on 6397: en 63/63, de 63/63 (all pass)

### representations en 7/8, de 8/8; images 7/7, unknown 10/10, persistence 5/5, transfer 9/9 per language
representations en: after reload the model's dark-pixel box starts 57 px higher up (784 to 727, top edge); de and 6394 passed. Not decided (journey tolerance or product).
Images now passes, so the caption journey fix and the camera fix hold on 6397.

## Summary table, 6397 (finished; the run had ended before the coordinator asked to stop it)

| Journey | en | de | Failures | Also on 6394 |
|---|---|---|---|---|
| controls | 14/16 | 14/16 | D6 geometry Cancel hangs | no |
| selection | 9/10 | 10/10 | one Ctrl/Cmd click did not add a row (watch) | no |
| switching | left for `settle` | | D2 (6394 results above) | |
| journey | 34/34 (both) | | | |
| editing | 24/26 | 24/26 | D3 (fixed in S26); "No example" keeps 282 rows | D3 yes, rows no |
| history | 24/31 | 24/31 | D7 crash in history edit (assigned); D8 alternative loses a row | D7 untested there (steps blocked); D8 no |
| surfaces | 39/44 | 39/44 | window order (journey, fixed); D5 palette and Escape slow during geometry; viewer Copy then Editor | first two yes |
| typologies | 63/63 | 63/63 | | |
| representations | 7/8 | 8/8 | model box after reload | no |
| images | 7/7 | 7/7 | | 6394 failed both |
| unknown | 10/10 | 10/10 | | |
| persistence | 5/5 | 5/5 | | |
| transfer | 9/9 | 9/9 | | 6394 failed (journey) |

### Next run
Everything again on the next build, in short groups with `repo capacity run --memory=2048 --jobs=1`: (controls selection journey) (editing) (history) (surfaces) (typologies) (representations images unknown persistence transfer) (switching). Probes: `journeys/probe-undo-slider-dec28.ts`, `journeys/probe-marquee-dec28.ts`.

## Round 5: build 6398
### history, five rounds of the history-edit steps (`history-round-{1..5}.json`); round 1 is the whole journey
| Round | en | de | "commit as New alternative" |
|---|---|---|---|
| 1 | 30/30 | 30/30 | pass, D8 passes |
| 2 | 7/12 | 7/12 | crash in both: `original publication full receipt is smaller than its already received effects`, then `no actor for instance 1` |
| 3 | 7/11 | 11/11 | en: `no new alternative` |
| 4 | 6/12 | 7/11 | en crashes already at "commit with Overwrite", de at New alternative |
| 5 | 7/11 | 6/12 | en crash at New alternative, de at Overwrite |

D7 is open on 6398: the history edit fails in 4 of 5 rounds in at least one language; when it faults it is always `[actor] original-turn.semantic InvariantViolated: original publication full receipt is smaller than its already received effects`, and the app is lost. The reactor panic of 6397 (`refusal slot cannot replace`) was not seen again.

### switching on 6398: all pass (D2 gone)

```
en 6 / 6
de 6 / 6
```

### editing on 6398
en 26 / 26
de 26 / 26
All pass, including D3 (Grid Shift+Ctrl) and restock then "No example".

surfaces, controls, representations, selection, journey, typologies, images, unknown, persistence and transfer were not run on 6398 (stopped for the compiler). Run them on the next build with `journeys/groups-dec28.sh <log> <names>`; expect the geometry Cancel step in controls to fail there as long as `settle` has not fixed it.

## Round 6: build of 29 Dec 01:47 (6401)

### history, five rounds (`r6-history-{1..5}.json`; round 1 = whole journey)
| Round | en | de | Failure |
|---|---|---|---|
| 1 | 30/30 | 26/30 | de "commit as New alternative": nothing happens, no fault; Finalize stays "currently not possible" |
| 2 | 11/11 | 11/11 | |
| 3 | 7/11 | 11/11 | en: same silent New alternative |
| 4 | 11/11 | 11/11 | |
| 5 | 8/12 | 11/11 | en CRASH after Accept: `value.refusal: replay receiving recovery requires its original native decoder` (`unsupportedOwner`), app lost |

Both are product faults (no journey change). The 6398 receipt crash did not recur.

### surfaces on 6401: en 40/44, de 40/44 (all product, all also on 6397)
Palette does not open within 10 s after a keyboard Restock while geometry runs, then Escape and the split-handle step cascade (D5); viewer Copy, then the click on Editor does not switch. The window-order journey fix passes.

### controls on 6401: first run 12/16 per language, rerun 16/16 per language
- D9 (intermittent, product): in the first run a length slider drag neither previewed nor committed (en: thumb at 14.6 m, field and pool stay 6 m, `controls/controls-en-2.png` of run 1, verdicts `r6-controls-1.json`; de: the slider was not offered, Details stayed on Photos). Two probes (`probe-slider-dec29.ts`, also with the preceding steps) and the rerun all drag fine. Not root-caused.
- Geometry Cancel: the preview object can be finished before Cancel takes effect, then nothing shows "stopped"; journey accepts that case now.

### representations on 6401: en 7/8, de 7/8 (journey error, fixed, rerun pending)
After the reload the Representations section was open, so the preview showed the transform gizmo (and a running geometry job), which the dark-pixel box counted (top 784 to 727). The step now measures on Identification after the job ends.

### Round 6 totals (final state per journey; reruns after journey fixes)
| Journey | en | de | Failures (verdict) | On 6398/6397 |
|---|---|---|---|---|
| history rounds | see table above | | crash once (`unsupportedOwner` replay receiving), silent New alternative twice: product | receipt crash gone |
| controls | 16/16 (first run 12/16) | 16/16 (12/16) | D9 intermittent slider drag: product suspect | passed |
| surfaces | 40/44 | 40/44 | D5 palette/Escape/split handle; viewer Copy then Editor: product | same |
| representations | 8/8 | 7/8 | de: section option not found by name after reload; step now picks by index, rerun not finished (disk) | |
| selection | 9/10 | 9/10 | D10 a Ctrl/Cmd click right after a plain click does not add the row; first run also `a` right after a click did nothing: product suspect, intermittent | 6397 en once |
| journey | 34/34 | | | |
| typologies | 63/63 (first run 61/63) | 63/63 | journey asserted the undo too early; fixed | 63/63 |
| images, unknown, persistence, transfer | 7/7, 10/10, 5/5, 9/9 | same | | |
| editing | 26/26 | 26/26 | | 26/26 |
| switching | 6/6 | 6/6 | | 6/6 |

## Round 7: build k (6404)
### history, five rounds (`r7-history-{1..5}.json`)
| Round | en | de | Failure |
|---|---|---|---|
| 1 | 30/30 | 30/30 | |
| 2 | 7/11 | 11/11 | en silent "New alternative" |
| 3 | 11/11 | 11/11 | |
| 4 | 11/11 | 7/11 | de same |
| 5 | pass | fail | de same |

No crash. "Commit as New alternative" does nothing in 3 of 5 rounds (product; no console error; Finalize stays "currently not possible").

### 6404 other groups (before 6405 arrived)
selection: 20/20, 18/20, 19/20 (of 3 runs); surfaces 43/44 per language (only viewer Copy); representations 8/8; journey 17/17 per language; typologies per summary; controls run 1 en 14/16, de 14/16, run 2 en 14/16, de 10/16: **D1 is back** (Ctrl+Z right after a slider drag does not undo within 30 s, both runs, both languages, no console error).

## Round 8: 6405 (guest of build k, new shell)
### history: rounds 2-5 pass (11/11 en and de), round 1 en 28/30, de 30/30
"Commit as New alternative" passes every time, no crash. Round 1 en: during seeding one + click left the count at 5 instead of 4 (watch: click applied twice or late).

### 6405 full set
selection 20/20 and 20/20, typologies 63/63, images 7/7, unknown 10/10, persistence 5/5, transfer 9/9, editing 26/26, switching 6/6, representations 8/8, each per language: all pass.

### D1 cause narrowed (6405, `journeys/probe-undo-now-dec29.ts`)
Ctrl+Z is applied, but pool row and Details are sometimes not repainted (3 of about 20; no console error); opening the History panel repaints them with the undone value. Controls on 6405: en 16/16, de 14/16 (this one). Product (shell refresh), relayed.

### Selection "a in the filtered pool" (`journeys/probe-select-dec29.ts`, de, 6405)
24/24 correct: `a` pressed 0, 150 and 900 ms after a click curates the newly clicked row, and click then Ctrl/Cmd click gives both rows. `a` does not act before the selection arrives. The step passed in both 6405 runs (20/20); the 6404 failures are consistent with the missed repaint above (not proven).

### Viewer Copy bisect (6405)
`STEPS` "switching Editor to Viewer and back|viewer Copy" is enough; the Copy step now switches to the Viewer itself. After its sequence (Command panel Edit list, mod+c on a row, Copy) the first click on Editor is ignored: the button takes focus, stays unpressed 15 s, no notice, no dialog, nothing covers it; a second click switches (`journeys/probe-copy-journey-dec29.ts`, `copyprobe/log.txt`). Shorter probes (`probe-viewer-trip-dec29.ts`) do not reproduce. Silent returns in `switchToSessionRoleNow` (`📐️layout-hotkeys/🔸️apply-named-layout/🟦️.ts`: app already has the role per `sessionRef`, or spawned app without an owner) are candidates, not proven.

## Round 9: build n (6406), `r9-*.json`
| Journey | en | de |
|---|---|---|
| controls 1 / 2 / 3 | 16/16, 16/16, 13/16 | 14/16, 14/16, 16/16 |
| history whole, edit steps twice | 30/30, 11/11, 11/11 | same |
| surfaces | 43/44 | 42/44 |
| journey, selection, switching, typologies, images, unknown, persistence, transfer, representations | all pass | all pass |
| editing | 25/26 | 26/26 |

- Undo after a slider drag not shown (guest repaint, known open): one language in each controls run.
- controls 3 en, g shortcut: "stopped" appears, then vanishes within 4 s and geometry is shown (once).
- surfaces de, grid GLB step: a + click on a reuse row during the Restock geometry job changed nothing within 10 s (once).
- editing en, Stock From Catalogue: "No example" keeps 282 rows, `evaluateGeometry` latest-wins cancelled (once).
- surfaces viewer Copy then Editor: both languages, known open.
- No redo failure and no count one too high seen.
- Reload of a changed document, 20 times: 2.4 to 4.3 s to the first row, none over 5 s.

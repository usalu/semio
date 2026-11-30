# Cad browser io and panels (interim, agent browser-io)

Status: 6020 was up for the first probes (staged hub 04:22), now down (wasm agent restarts it). Probes: `probe-io.ts`, `probe-palette.ts`, `probe-click.ts` (en only so far, de not run).

## What the commands really are (palette probe on 6020, plus source)
| command | palette id | real behaviour | evidence |
|---|---|---|---|
| Import CAD File / CAD-Datei importieren | `window-action.importCadFile` | A window action taking args `{name, payload}`. It opens NO chooser. Run bare from the palette it dispatches with empty name/payload and is refused with notice `cad.import-unknown-format` ("The operation was refused (cad.import-unknown-format)."). | probe-io: DIALOGS [] + that notice; `🎮️commands/📥️io/🦀️.rs:33-50` (`admit_cad_import(name, len)`) |
| Load Raw Request / Rohdaten laden | `command.app.cad...#editor.loadRawRequest` | The real file-picker gesture: emits `Effect::RequestFileOpen{import_action:"importCadFile", read_as:"dataUrl"}`; this opened a filechooser (FILECHOOSER logged). | probe-io; `📥️io/🦀️.rs:119-137` |
| Import Document… | `command.app...#editor.importArtifactDocument` | Shell artifact-level native file open (ellipsis = picker); the gesture the stdio acceptance journey uses. | probe-palette |
| Export Document | `...#editor.exportArtifactDocument` | Shell artifact-level natural save (download + notice `shell.documentTransfer.file-saved`). | stdio acceptance `naturalExport` |
| Save Current… / Aktuelles speichern | `window-action.saveCurrent` | Has an args form (Format select STEP/OBJ/STL, default STEP). Needs a window view context and a solid in the pane, else fault `cad.export.empty-pane`. | manifest:106-110; `📥️io/🦀️.rs:100-113` |
| Save In Play | `command...#editor.saveInPlay` | Downloads `cad.modelspace.spatial.dsl` (or a STEP when solids exist). | probe-io download name |

## Journey gesture faults (cad-journey-io.ts)
1. Wrong command for the picker: it must use "Load Raw Request" / "Rohdaten laden", not "Import CAD File". (journey)
2. `c.palette()` in journey-kit presses Enter on the cmdk-highlighted row; cmdk matches descriptions too, so typing "Save Current" highlights "Save In Play" (its description contains "current"). Enter ran Save In Play and downloaded `cad.modelspace.spatial.dsl`; the old journey's 30 s download timeout came from the second Enter. Fix: click the row by `data-command-item-id`. (journey, journey-kit.ts)
3. Notice code in the staged hub is `cad.import-unknown-format` (hyphen); source (`📣️fault-notices/🦀️.rs`) uses `cad.import.unknown-format` (dot). The staged hub predates the dotted rename; journey assertions must accept the source code and mark the staged one as "fixed in source". (stale staged hub)
4. Product observation: the bare `importCadFile` palette entry is a dead end for a human (no args form for name/payload). Product candidate: hide it from the palette (`.in_palette(false)`, like the engagement commands) since "Load Raw Request" is the entry. Open, owner `🧭️app-manifest/🦀️.rs:79`.

## Environment
Chromium was killed twice mid-run (memory pressure, ~0 free pages, many rustc). Runs must be retried; keep one browser at a time.

## Open
Click-probe of Save Current args form, OBJ/STEP/DWG/refused/cancel import, Import Document, panels and viewer: pending 6020.

## Written (not yet run: 6020 down since the session restart)
- `cad-journey-io.ts` rewritten: picker via "Load Raw Request" / "Rohdaten laden"; rows clicked by `data-command-item-id`; steps: bare Import CAD File refusal, OBJ, STEP, DWG (imported or refused), unknown format notice, oversize, cancelled picker, Save Current as STEP/OBJ/STL (format chosen in the args form, filename extension asserted), Export Document. Needs probe confirmation: the Save Current args-form control (`chooseFormat` tries option, radio, select), the German label "Dokument exportieren" (unverified; the English row id `editor.exportArtifactDocument` is what is clicked), whether a STEP fixture without a body is accepted (a refusal would then be the correct result: adjust the fixture).
- `cad-journey-panels.ts`: Catalogue (+1 object), Inspection rows (en/de names from `TERM`), Inspection edit via Patch Selection (inspection rows are read-only in source `🔍️inspection/🦀️.rs:51-85`, so the edit goes through the command; field order name/value is a guess), Window Options (Sun group), Utilities (Dislocate), Projection (3 group names + 20 leaf labels en/de from `world3d/🦀️.rs:246-351`, plus state flip on selecting another leaf), Settings language switch (html lang + "Form"/"Shape").
- `cad-journey-viewer.ts`: `[id="playground.navbar.roles.viewer"]` switch, one Shape window and no editor windows, chip Viewer/Betrachter, canvas bytes, no Add/Duplicate/Delete/Undo rows, Delete key keeps the tree, Save Current from the viewer. Syntax-checked with `bun build` only.
- `journey-kit.ts`: added `loadRaw` and `exportDocument` names (en/de).

## Table (step, en, de, cause, owner file)
| step | en | de | cause | owner |
|---|---|---|---|---|
| Import CAD File opens chooser | FAIL (old) | not run | journey gesture wrong: command takes `{name,payload}`, picker is Load Raw Request | `cad-journey-io.ts` (fixed) |
| bare Import CAD File | refusal notice `cad.import-unknown-format` seen | not run | staged hub older than source dotted code `cad.import.unknown-format`; palette dead end (product candidate: `in_palette(false)`) | `🧭️app-manifest/🦀️.rs:79` |
| Load Raw Request chooser | FILECHOOSER fired | not run | works | n/a |
| Save Current | download `cad.modelspace.spatial.dsl` | not run | journey: Enter ran Save In Play (cmdk description match); real row is `window-action.saveCurrent`, args form | `journey-kit.ts` palette(), `cad-journey-io.ts` (fixed) |
| Save Current format/ OBJ/STEP/DWG/refused/oversize/cancel | not run | not run | pending 6020 | |
| panels, viewer | not run | not run | pending 6020 | |

## Decision applied (coordinator)
- `🧭️app-manifest/🦀️.rs`: `loadRawRequest` is now "Import CAD File" / "CAD-Datei importieren" with a new description (file chooser, formats, scene vs object) and use_when; `importCadFile` is `action_with(bounded_catalog("Import CAD File Content" / "CAD-Dateiinhalt importieren", Mutation).in_palette(false))` (a different label keeps labels unique). Mirror updated in `🌉️mcp/🧪️tests/🧱️source-builders/🦀️.rs:167,210`. No other file or fixture contains the old labels (grep over `✏️s` and `🧰️framework`).
- Same pattern elsewhere: raster (`importPng` visible, `importPngFile` internal) and remodel (`importFrames`) already follow it. puzzle3d and process3d `RequestFileOpen` import actions were not audited.
- Not compiled: lane A (aa7a78b702f44b378) was asked to run the narrow manifest, command-fixtures and file-effects tests. Result pending.
- `journey-kit.ts`: `c.palette(command, id?)` clicks the row (id suffix or label prefix) instead of pressing Enter; wasm agent informed. `cad-journey-io.ts` now asserts the palette offers `loadRawRequest` once and `importCadFile` never.
- Still unrun: all three journeys, en and de, until 6020 is back.

## Live runs on 6020 (staged hub: old labels, `CAD_STALE_HUB=1`; all via browser-turn.sh)
Kit root cause found: the cmdk input KEEPS its text after Escape, so the next `palette()` typed onto the old query ("Add ObjectImport CAD", zero rows). Fixed in `journey-kit.ts` (`input.fill("")` before typing; wasm agent's `(?![a-z])` regex fix kept). This was also behind the editing journey timeouts together with the regex fault.

io, en, run 2 (before the page died):
| step | result | cause | owner |
|---|---|---|---|
| open example | PASS | | |
| palette offers picker, not payload action | FAIL | staged hub still lists `window-action.importCadFile`: source already hides it | manifest (source fixed, not compiled) |
| OBJ / STEP import | FAIL, notice `cad.import-unreadable` | old staged hub; source import-admission reads the payload text directly. Not proven the new source accepts my fixtures | `cad-io/🚪️io/🛡️import-admission`, rebuild needed |
| DWG | PASS (refused `cad.import-unreadable`, tree unchanged) | | |
| unknown format | PASS (`cad.import-unknown-format`) | | |
| oversize | FAIL: no cad notice; the shell refuses with `file-import.envelope` ("larger than one document may be") and logs console errors | shell-level refusal precedes the cad notice; assertion should accept the shell refusal | `cad-journey-io.ts` |
| cancelled picker | FAIL: no filechooser after the oversize error (cascade) | | |
| Save Current | no download. Args form = two select triggers (`Demo`?, `STEP`); `chooseFormat` rewritten to click the trigger then option and submit | journey | `cad-journey-io.ts` |
| Export Document | FAIL, `shell.documentTransfer.export-failed cad#1 ... file-import.envelope` | probably cascade of the oversize attempt; unverified | |
Run 3 (new chooseFormat): the page closed at the first import (memory pressure on this host or a hub crash on OBJ import; not distinguished), so every later step is not-run.

NOT run: de for io; panels and viewer en and de (cad-journey-panels.ts, cad-journey-viewer.ts); Rust narrow tests (lane A busy with workspace tests, no result).

## Coordinator follow-up (import validity, export-failed, oversize, memory)
1. Import payload validity (source): `import_obj_object` calls `kernel.import_obj(text, 0.01)` and `import_step_object` calls `stdio step geometry::import_step` (`🚪️io/🦀️.rs:405-418`). My old OBJ had faces `1 2 3, 1 2 4, 1 3 4, 2 3 4`, which are inconsistently oriented (edge 1-2 runs the same way twice), so a manifold-checking importer may refuse it: the `unreadable` result can be MY fixture fault, not a product fault. Fixed: OBJ now has outward-consistent faces (`1 3 2, 1 2 4, 1 4 3, 2 3 4`), STEP is the real fixture `🗄️stdio/.../ap214/🪆️subsets/6️⃣cc6/🧪️tests/🧫️fixtures/📍️cut-vertex-touching-boxes/🅰️operand-a.step` (15 KB, copied at run time, override with `CAD_STEP_FIXTURE`). Not rerun (see 4).
   Source inconsistency found: the chooser `accept` list in `🎮️commands/📥️io/🦀️.rs:~129` offers `.dsl,.spatial.dsl,.spk,.ops,.stp,.step,.obj,.stl,.glb`, but `CadImportFormat::of_name` (`🛡️import-admission/🦀️.rs:~70`) knows only stp/step, obj, stl, glb, json, dwg. A `.dsl`, `.spk` or `.ops` file is therefore always refused as unknown-format, and `.json` and `.dwg` are not offered by the chooser. Owner: `📥️io/🦀️.rs` (accept list) and import-admission; fix needs the owner's decision which list is right.
2/3. Export-failed alone and the oversize message: not reproduced; probe `probe-export-heap.ts` is written (fresh page, Export Document, console/notice capture, then oversize with the visible new text and notices) but could not run (4). Evidence from the earlier run: oversize makes the shell raise `file-import.envelope: The file arrived with an invalid chunk envelope, or is larger than one document may be.` in the console; whether a localized message is shown to the user is unconfirmed.
4. Page loss: the earlier crash is consistent with host memory pressure: `vm_stat` shows ~5 k free pages (16 KB each, ~80 MB), 2.0 M pageouts, and several `ld` linker processes of 0.3 to 1.0 GB RSS from the lane builds. Three consecutive Chromium launches were then SIGKILLed by the OS before the page existed (`process did exit: signal=SIGKILL`), so no JS heap or wasm memory number could be taken. The probe records `Performance.getMetrics` JSHeapUsedSize and `performance.memory` after load, after export and after oversize; rerun it when memory is free.
5. panels and viewer en/de, io de: not run, same reason.

## Chooser = admission (source fix, uncompiled)
- Finding: `.dsl`, `.spatial.dsl`, `.spk`, `.ops` appear nowhere else in the cad plugin: `importCadFile` never decoded them (scene needs `.json`), so the chooser offered four unimportable extensions plus mime types, and omitted `.json`, `.dwg`. Those are natural document formats of the shell's "Import Document…" row, not of Import CAD File.
- One source of truth: `CadImportFormat::extensions()` (`🚪️io/🛡️import-admission/🦀️.rs`): step+stp, obj, stl, glb, json, dwg. `of_name` and the new `cad_import_accept()` derive from it; the chooser (`📥️io/🦀️.rs`) uses `cad_import_accept()` = `.dwg,.glb,.json,.obj,.step,.stl,.stp`. TS twin: `CAD_IO_IMPORT_EXTENSIONS`/`cadIoAcceptFilter()` in `🚪️io/🟦️.ts` (now includes `.stp`). Fixture: `accept` array in `🧪️tests/🧫️fixtures/📥️import-admission/🔣️.json`.
- Law tests: Rust `the_chooser_offers_exactly_the_extensions_admission_reads` (fixture == offered; every offered admits, case-insensitive; every importable extension offered and round-trips through `of_name`; the four natural extensions are neither offered nor admitted), `load_raw_request_emits_file_open_effect` now asserts the accept string; TS formats test compares to the fixture `accept` (bun: 5 pass). Rust tests await lane A (aa7a78b702f44b378, asked).
- Note `maximumBytes` is 49152 (48 KB): any import above it is refused as oversize; my STEP fixture is 15 KB.

## Final runs on the rebuilt hub (16:2x, no stale labels; `browser-all.sh en|de`, `io2` = exports first)
Counts: io en 8/12, io de 8/12; panels en 2/7, de 1/7; viewer en 3/5, de 3/5. Results in `🗑️generated/all-*.json`, `io2-*.json`.

| step | en | de | cause | owner file |
|---|---|---|---|---|
| open example | PASS | PASS | | |
| Save Current as STEP / OBJ / STL (download, extension asserted) | PASS | PASS | earlier failures: journey (Execute button, format select), and cascade of the oversize attempt | journey fixed |
| Export Document | PASS | PASS | earlier `export-failed` = cascade of the oversize attempt (confirmed by reordering) | |
| palette: one picker row, no payload action | PASS | PASS | new manifest live | `🧭️app-manifest/🦀️.rs:79,105` |
| valid OBJ / STEP import | FAIL notice `plugin.internal` | FAIL same ("Der Vorgang wurde abgelehnt (plugin.internal)") | PRODUCT FAULT, root cause not confirmed: refusals for DWG and unknown format are typed and pass, so the failure is after admission and slice charge, in the decode/emit or window-transient step. No console detail. Suspects: `✏️editor/🧵️retained-command-tools/📥️import-file/🦀️.rs` (step, after the charge loop: `cad_retained_reduce`, `window_transient::addressed(view, transient)?`) and `🎮️commands/📥️io/🦀️.rs:33-50` (`cad_import_object_emit`, empty `child_preparations`). Needs a Rust test that drives the retained job to completion with the real OBJ/STEP fixtures (lane A). | lane A |
| DWG | PASS (typed refusal) | PASS | any real DWG exceeds the 48 KiB ceiling (see below) | `🛡️import-admission/🦀️.rs` `CAD_IMPORT_MAXIMUM_BYTES`, fixture `maximumBytes` |
| unknown format | PASS (`cad.import.unknown-format`) | PASS | | |
| oversize (20 MB) | FAIL: no notice | FAIL | PRODUCT FAULT: the shell's staging refuses above 4 MiB (`🧰️framework/🔨️modules/🎠️kernel/🎞️media-jobs/🦀️.rs:642-690`, `file-import.envelope`) as a console error only; no user-visible notice (`noticesSeen` empty), and the message is a fixed English string. It also wedges later picks: the next chooser never opens (`native-return-refused ... invariant-violated`). Files between 48 KiB and 4 MiB are refused by cad as `cad.import.oversize` (not exercised). | `media-jobs/🦀️.rs`, shell notice mapping |
| cancelled picker | FAIL: no chooser (cascade of the row above) | FAIL | same | |
| panels: Catalogue +1, Inspection edit, Window Options Sun, Projection perspective labels, Settings language | FAIL | FAIL | journey tuning against the live DOM still open (see notes) | `cad-journey-panels.ts` |
| viewer switch, no edit rows, export from viewer | PASS | PASS | | |
| viewer tree has objects, Delete key | FAIL | FAIL | viewer shows no Artifact tree rows (`treeitem` count 0) after the switch: either the viewer has no panel (then the journey asserts the wrong thing) or its tree is empty; unclassified | `cad-journey-viewer.ts` / `👁️viewer` |

Live DOM facts for the journeys: panel tab labels en `Artifact, Catalogue, Inspection`; de `Dokument, Katalog, Inspektion` (source `📌️panels/🗿️artifact/🦀️.rs:38` says "Artefakt": product/source discrepancy to settle; kit `panelNames.de.artifact` now "Dokument"). Save Current form lives in the Shape window Actions pane: select trigger (default STEP) then `#framework.window.cadPlayShape.action.saveCurrent.execute`; Execute stays `aria-disabled` until a format is picked explicitly. Window chrome toggles `Projection`, `Window Options`, `Actions`, `Search`, `Utilities` (`data-slot=window-pane-chrome-toggle`); role switch buttons `Editor` / `Viewer` (`button-group-item`, shortcut mod+alt+V).

Panels open items: Catalogue assertion "no object rows" (object rows are `N Label` treeitems, present only after the Artifact tab has rendered); Patch Selection opens no input form in the dialog (arg form is in the window Actions pane like Save Current); the Sun group is not in Window Options text (find its toggle); the Projection perspective leaf labels (Fisheye, Panini, strength, shift) appear only after selecting Curvilinear; Settings language is not a `role=option` list (use `seatLocale`'s approach); de "Utilities" chrome toggle is probably localized.

DWG ceiling decision requested (lane A, aa7a78b702f44b378): recommended option (a), import ceiling from the shell staging maximum (4 MiB) with the retained wire raised to match and one value in Rust, fixture and TS.
Environment: Chromium launches were SIGKILLed under memory pressure for a while; heap/wasm memory was never measured (`probe-export-heap.ts` written, unrun).
Files this agent changed: `cad-journey-{io,panels,viewer}.ts`, `journey-kit.ts`, `browser-all.sh`, `probe-export-heap.ts`, and in source `🧭️app-manifest/🦀️.rs`, `🚪️io/🛡️import-admission/🦀️.rs`, `🚪️io/🟦️.ts`, `✏️editor/🎮️commands/📥️io/🦀️.rs`, the two editor test files, the `import-admission` fixture and its TS test, and `🌉️mcp/🧪️tests/🧱️source-builders/🦀️.rs`.

## Large-import agent note (a85f67793eb9b8201), not yet in any hub
Import CAD File now uses the paged original-media picker (read_as none, max 8 MiB); format is sniffed from leading bytes (no file name); notices no longer carry `{name}`; oversize gives the shell's localized import-size-limit notice. Journey adapted: unknown-format accepts `unknown-format|unreadable`, oversize accepts `oversize|capacity|size-limit`, notice filter includes `shell.*size-limit|import` codes. The oversize cascade, the OBJ/STEP `plugin.internal` and the 48 KiB ceiling findings above describe the current hub and may be superseded; rerun after that hub is staged.

## Follow-up round (panels truth, viewer, Dokument, memory)
Viewer: en 5/5, de 5/5 (rewritten: the viewer declares no panels, same as the other plugins' `👁️viewer` dirs (energy, playbook, lowpoly, draw, process3d, imperative, reasoning, trinity: none define panels), so an empty tree is by design; Delete in the viewer leaves the Editor tree unchanged).
Dokument vs Artefakt: the framework resolves the well-known Artifact panel tab to "Dokument" in German (`🧰️framework/🔨️modules/🖱️ui/📜️declaration/📐️layout/🧭️layout-contract/📋️context-menu-requests-and-panel-tabs/🦀️.rs:144`, also `🌐️i18n/🧭️shell-chrome/🟦️.ts:111`), overriding the cad-local label; the cad label (`✏️editor/📌️panels/🗿️artifact/🦀️.rs:38`) said "Artefakt" and was dead. Fixed in source to "Dokument" (uncompiled; no test pinned "Artefakt" in cad).

Panels, live DOM truth per step (en / de):
| step | en | de | truth / cause | owner |
|---|---|---|---|---|
| Catalogue row adds an object | FAIL | FAIL | PRODUCT FAULT: clicking any Catalogue row dispatches `addObject`, console `input #5 addObject refused: dispatch-failed ... interactive-job.worker-continuation`, notice `interactive-job.worker-continuation`, Objects count stays 24. Same family as the OBJ/STEP `plugin.internal`. Generic fallback at `🔌️plugin/🧵️retained-command/🔄️full-operation/🦀️.rs:444-447`; the cause text (`view.callback or qualification`) is never shown. Duplicate Object panics (`value/🗂️ordered/🦀️.rs:105`, wasm agent). | framework retained-command + cad retained tools |
| Inspection property rows | PASS when an object is selected | PASS | all 7 localized row labels present (en/de from TERM) | |
| Inspection edit | FAIL | FAIL | Inspection has no inputs by design (read-only rows, source `🔍️inspection/🦀️.rs`); the edit path is Translate Selection, whose form is not confirmed; the journey now asserts read-only plus the command path and fails with the field count as evidence. The step also cannot start while the Catalogue add is broken (no selection source) | `cad-journey-panels.ts` |
| Window Options: Sun group | PASS | PASS | text is CSS-uppercase (`SUN`); asserts Sun/Sonne, Enabled/Aktiviert, Azimuth/Azimut, Elevation/Höhe, Intensity/Intensität | |
| Utilities | PASS | PASS | en toggle `Utilities` shows Dislocate; de toggle is `Hilfsmittel` | |
| Projection labels (13 leaves + Parallel/Perspective) | label check PASS after settle; click step FAIL | same | a first de snapshot after 1.5 s showed English labels (Orthographic, Axonometric ...) in the Projection chrome panel: the sources are English literals in the wgpu shell (`🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔲️windows/🧱️chrome-paint-and-navbar/🦀️.rs:56-110`, documented as mirroring the React tree) and the TS twin `♾️infinite/🌍️world/🎨️r3f/📐️projection/🏷️projection-templates/🟦️.ts:40-111`; later runs found the German labels, so either a late re-render or two panels (Window Options is localized via `world3d/🦀️.rs:246-351`). Unresolved: whether the Projection chrome panel is localized at first paint. Row click is intercepted by a tooltip/trigger span; journey now force-clicks | shell chrome / journey |
| Settings language | PASS | PASS | Settings tab, language combobox (English/Deutsch), `html lang` and window names switch | |

Not fixed: the German Projection chrome literals (two shells, needs an owner decision on a shared label source).

## Memory (d), measured before the HOLD (en, 6020, new hub, headless Chromium, one page)
Run 2 (CDP `Performance.getMetrics`, stopped by the coordinator after 14 of ~29 use rounds, 5 min of scripted use: tree selection, canvas hover, palette open/close):
- after boot (17:02:23): JS heap used 106 MB, total 161 MB, DOM nodes 3012.
- use-14 (17:07:46): JS heap used 135 MB, total 200 MB, DOM nodes 4174. Growth about +29 MB heap and +1160 nodes in 5 min of use; not proven to be a leak (no forced GC, 14 samples only).
Run 1 (no CDP metrics, `performance.memory` only): `usedJSHeapSize` stayed at 104 MB over all 31 samples across 10 min (Chrome quantizes this number, so it shows no growth above its resolution).
Not measured: wasm memory (the init-script hook only sees `WebAssembly.Memory` created on the main thread and returned an empty list, so the hub wasm and the 4 extensions live in a worker or are not constructed through the global; no byte count), renderer RSS of this page (the `ps` filter lists renderers of all browsers; the series 1273 to 106 MB is other agents' processes, not this page), the 10-minute end value of run 2, de.
Host: free pages stayed near 5 k (16 KB pages) with several `ld` processes of 0.3 to 1.0 GB; Chromium launches were SIGKILLed three times in a row; the coordinator then declared HOLD (memory exhausted).
Probe: `cad-memory-probe.ts` (MINUTES env), samples in `🗑️generated/journey/cad-memory-en.json` (run 1, overwritten only at the end of a run; run 2 printed `MEM` lines to `🗑️generated/mem-en.txt`).
Run 2 samples in between: use-4 92 MB used / 96 MB total (a GC dropped it), use-9 130 / 204 MB, use-14 135 / 200 MB: the heap oscillates between about 92 and 135 MB, so the +29 MB above is one pair of points, not a trend. Peak seen: 135 MB used, 204 MB total.

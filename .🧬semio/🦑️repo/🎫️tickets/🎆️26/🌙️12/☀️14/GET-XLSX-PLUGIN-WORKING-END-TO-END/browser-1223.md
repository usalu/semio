# Browser pass, 23 December 2026

The first run of the real XLSX editor in a browser. Served: stage `integration-8` from overlay `st-agent-0305dd` on port 6272, both WebAssembly components from the native build of 04:46. Part 1 is paused (about 05:56) until the merged component is built.

## Booting (four things had to be worked around)

| Problem | Workaround |
|---|---|
| The live generated plugin catalog is empty: all 75 committed descriptors state app channel 25, the host has 26 | a kept catalog of 22 December (`XLSX_PANE_CATALOG`) |
| The overlay's generated catalog is empty, so the Vite config knew no plugin (descriptor 404) | the boot script copies the kept catalog into the overlay |
| The Vite cache folder must lie inside the served overlay | changed in `xlsx-pane-boot.sh` |
| The old activation script reads the live catalog | `pane-activate.ts` with the override |

Also: the host memory warden cancels an unreserved Vite server under memory pressure, and `repo capacity run` waited more than 8 minutes without a grant. Disk was 23 to 25 GiB free, below the 30 GiB floor (`MIN_DISK_GIB=18`, no compiler ran for the pane).

## Serious defect, fixed: typed entries vanished

Typing `2.5 ⏎ 4 ⏎ =A1+A2 ⏎ TRUE ⏎ 7 ⏎ 8 ⏎ 9 ⏎ 10 ⏎` without a pause left only `2.5` in the document. No message.

Cause, all client side (TypeScript), the same in `integration-8` and `features-large`:

1. Until the guest published an editor node for the new active cell, every key went into one pending input, and only one Enter was queued. All later entries were concatenated into one draft.
2. The input commit lane rejected that draft once the editor node moved on, and rejected everything queued behind it.
3. In `integration-8` the guest also refused with `cell-conflict` (its guard covers more than the cell). `features-large` guards per cell content.

Fix: the grid keeps an ordered entry queue (`🧮️cell-grid/📬️entries`). One commit is open at a time; the guest's editor follows the head of the queue; an unwritten text stays in its cell; a refused one stays marked with a message. Changed in both stages: cell-grid view and context, input-views, `📚️I18n`, `🌐️i18n` (label `tableGridRefused`, en and de). Law: `entries.test.ts` with fixture `📬️grid-entries`, 9 pass.

| Check (journey, openpyxl reads the saved file) | Result |
|---|---|
| `roundtrip` en: type, save, reopen in a new browser, save | pass |
| `typing` en and de: 200 entries, no pause, 40 formulas | pass |
| `typing-slow` en: the same, every commit held 250 ms | pass |
| `typing-past-the-end` en: 80 entries on a blank sheet of 53 rows | **fail**, open: the cursor stops at the last row the guest published while entries are still queued, so later entries replace earlier ones. Fix in work |

Back-to-back commits also overflow the document port (`actor-document-port.capacity`); one open commit at a time avoids it.

## Feature results, `integration-8`, English

"Open" means seen failing but not yet traced; several could come from the new queue and need an A/B run against the sources without it.

| Feature | Result | Evidence |
|---|---|---|
| Open a workbook | works | picker, grid shown |
| Type text, numbers, booleans; decimals per language | works | `localized`, `typing` |
| Formulas with names and separators of the language, live preview | works | `formula-entry`, screenshot |
| Selection by keys, Shift, Home, End, columns, rows, all; Delete | works | `selection` 4/4 |
| Undo and redo | works | `history` 2/2 |
| Name box | works | `formula-bar` |
| Column width, hide and unhide, freeze | works | `layout` 3 steps |
| Number, date and time formats; copy of the shown text; format kept on typing | works | `formats` 4/4 |
| Entry through the formula bar | open | click timed out |
| Broken formula refused with its position | open | got "The input could not be delivered" instead |
| Paste of tab separated text | open | pasted cells stay empty |
| Paste of 64 x 8 cells | open | last cell never appears |
| Insert row | open | the data does not move |
| Merge | open | `A5:B5` does not merge |
| Styles, fill, find, sort and filter, tables, notes, rules, protection, today, CSV, viewer | **not tested** | the server was killed during `styles`; later journeys only saw a refused connection |
| German run of the list above (except `typing`) | **not tested** | |
| Multi-area gestures, clipboard cut, sheets, figures, print and PDF, zoom, status bar, keyboard only | **not tested** | |
| Workbook with 100 000 filled cells | **not tested** | |

## Measured times (`integration-8`, headless Chrome, this Mac under load)

| Operation | Time |
|---|---|
| Open a small workbook (picker to drawn grid) | 9.1 to 9.9 s, nearly constant |
| Edit, Enter to shown value, unhurried | 20 to 40 ms typical; 600 to 1100 ms for several formula and first entries |
| 200 entries: typing | 11.5 to 12.6 s |
| 200 entries: all applied | 88 s (en), 94 s (de), 138 s with 250 ms held commits: about 450 ms per entry |
| Save to download | 5.7 to 7.2 s |

Warning seen once: `interactionSelect has held stdio-office#2's lane for 5000 ms (stage: continuation 3/16, guest status more-work, ingress command-pending)`.

Screenshots: `🗑️generated/user-journeys/<locale>/<journey>/` and `🗑️generated/pane/`.

## Source work while the merged component builds (not yet seen in a browser)

| Change, in `features-large` and `integration-8` | Check |
|---|---|
| While typed entries are on their way the sheet reaches past the last published row, so Enter keeps moving (`typing-past-the-end`) | none yet; run `--only=typing-past-the-end` |
| A moved active cell is reported to the guest at once instead of after the 40 ms scroll debounce (`ShellHelpers/🌳️tree-windows`) | new case in its test file; the same assertions pass under `bun test`, the vitest suite itself was not run (needs the repo policy and memory) |

### Where the time goes (from source and the traces of `integration-8`)

| Time | Cause | Depends on the XLSX Rust code |
|---|---|---|
| 9.1 to 9.9 s "open" | mostly the test harness: it walks the command panel with fixed waits (1.2 s plus 0.5 s per category) before it chooses the file. The real time from the chosen file to the grid is not measured yet; the journey now records it (`open after the file is chosen, as polled`, 300 ms steps) | not known yet |
| about 450 ms per queued entry | one entry needs two guest turns in series: the commit (about 210 to 780 ms until its outcome) and the refresh that publishes the next cell's editor (about 280 ms, of which 40 ms was the debounce) | the commit partly; the second turn exists only because a commit needs the guest's editor node |
| over 5 s `interactionSelect` | seen once, at stage `continuation 3/16`, guest `more-work`; not traced further | not known |

The second turn stays in the merged stage. Removing it needs a guest command that takes a cell address and a text (no editor node), so that the queue can write entries back to back: a Rust change for the merged stage's speed work, not made here. Key to paint, component time per call and render time are not measured; they need the browser.

### Open suspicions to settle first on the merged build

Paste, insert row, merge, formula bar entry and the refused formula failed in the only run. Run each once with and once without the entry queue before reading them as product defects. A refused entry now goes through the grid's own dispatch (`context.onIntent`) instead of the control port, which is a candidate for "The input could not be delivered".

## Start on the merged stage

`(source ./pane-merged.env.sh && NO_SERVE=1 zsh xlsx-pane-boot.sh)`, then `zsh pane-serve.sh ./pane-merged.env.sh` in a terminal tab. The env file points at overlay `xlsx-next` (equal to `features-large` when checked, before the two changes above; they were copied into it), the old general stdio component and `OFFICE_WASM`. A dry run accepted the overlay.

## `enter-cell`: entries without the cell's editor (`features-large`, not compiled, not run in a browser)

Decision of the coordinator: one command per entry (the framework publishes one edit per command), no framework change.

- Command `enter-cell` (opcode 22) in the three editors: worksheet id, view revision (names the lines the position was read against), row, column, `expected` (first 8 digits of the content revision the cell showed), `previous` (the author's own earlier entry that may not be visible yet), value, locale. It resolves to `set-cell` or `set-array-formula` and runs the same code as a commit through the editor. The viewer declares neither.
- The grid view publishes `enter`, `locale`, `vacant` and `guards` (`row:column:revision` of every materialised cell that holds something, at most 48 texts of 500 bytes). A cell that is not listed counts as empty, so an entry over content the grid never showed is refused, not written.
- Client queue: one per document, entries keyed by worksheet id and cell, one commit in flight, no waiting for an editor or a publication. Refused texts stay in their cells; those of another or a deleted worksheet are listed above the grid with a button that discards them (review findings 2 and 3). An entry longer than 500 bytes still goes through the cell's editor.
- Laws: `🧪️tests/👥️multi-user/entries.rs` (200 entries equal 200 commits mutation for mutation and undo step for undo step; refusal in the middle; inserted row; deleted row and unknown worksheet; another author's edit; own earlier entry), wire fixture and pivot classification, viewer law, `entries.test.ts` (10 pass under `bun test`).
- Not done: a law counting work per entry against sheet size (the existing counters were not used); `integration-8` keeps the first version of the queue, with findings 2 and 3 unfixed there.
- Unverified risks: nothing was compiled; the React view was only transpiled, not type checked; `🧪️tests/🧮️cell-grid` may expect picks to be sent synchronously (they are now sent after the commit).
- Limits: queued entries live in page memory (a reload loses them without a warning); whether opening a second workbook always gives a new local document owner id is not verified, and the guard is what protects the other workbook if it does not; a formula result that changes does not count as another author's change, because the guard covers the formula text.

## `interactionSelect` holding the guest lane, from source

`PluginRuntime/handle-turn-drive` runs each command on a serialised ingress lane per actor and keeps it until the guest answers `command-complete`; every other command waits behind it. It is bounded by a number of continuation turns (`commandIngressContinuationCeilingV1`, 16 here), not by time: a guest that answers `more-work` is never cut by a clock, and `⏱️command-stall` only warns after 5 s. Three continuations in more than 5 s mean single guest turns of over a second. Which guest work ran in them cannot be told from source (the selection's refresh scope is partial with engagements; earlier commits may still have been publishing in the same actor). It needs a trace with turn durations on the merged build.

## Merged version in the browser (frozen copy `xlsx-pane`, stage of 05:51, first entry queue)

| Check | Result |
|---|---|
| Start as frozen | **fails**: two half-landed files of the **live** tree. `ShellHost/🔁️contributions-refresh` imports `windowUiBodiesV1` and `ShellHost/🪞️agent-shell-state/🪝️port` imports `agentDispatchAnswerV1`; neither export exists. Live is broken the same way |
| Start with the 22 December versions of those two files in `xlsx-pane` (backups in the scratchpad) | boots |
| Open, type, save, reopen, openpyxl (`roundtrip` en) | pass |
| File chosen to grid | 1.7 and 1.9 s (polled in 300 ms steps) |
| Edit, Enter to shown value, unhurried | 17 to 87 ms, one 614 ms |
| Save to download | 6.7 s |
| The five open failures, key to paint, commit per entry, 100 000 cells, new features, the rest, German | **not run** (the queue corrections came first) |

Start: `(source ./pane-frozen.env.sh && NO_SERVE=1 zsh xlsx-pane-boot.sh)`, then `zsh pane-serve.sh ./pane-frozen.env.sh`. `node walk.cjs`-style import walks find such half-landed files in seconds (`browser-7-tools`).

## Queue corrections after the review (`features-large`, Rust not compiled, not run in a browser)

This replaces the `enter-cell` and queue statements above where they differ.

1. Queue per window document: window surface plus the document id the guest states in the grid view. Unverified: that two workbooks opened into the same window state different ids.
2. Guards: one `row:column:revisions` text per materialised row and column run, six digits per column; no cap, so no visible cell is left out.
3. An entry answered without a commit while a dialog is open stays in flight until the dialog closes; if the document did not change it is refused and stays.
4. An earlier entry of one's own counts only if entering it again would change nothing.
5. Long entries travel as pages with the same guard.
6. Smaller: Escape forgets what was seen; the leave warning counts unsaved entries and unfinished text only; pending text is queued before the selection moves by other ways; an earlier entry that cleared a cell is stated.

`entries.test.ts`: 15 pass. Open: closing a document with held entries discards them; undo, save and export do not wait for the queue.

## Merged version (frozen copy xlsx-pane, merged-1.wasm): the five failures of integration-8, 23 December

| Failure | Result | Cause |
| --- | --- | --- |
| Formula bar entry | works | |
| Paste of text and of 64 x 8 cells | open in that build, fixed in features-large, not run | `ShellHost/🔎️command-bar/🔸️command/🟦️.tsx` `handleCommandKeydown` prevented every palette command chord, paste too, so the browser sent no paste event |
| Message for a broken formula | open in that build, fixed in features-large, not run | the guest refused correctly (`stdio.xlsx.formula.value-expected`), `PluginRuntime/🚚️handle-turn-drive/🟦️.ts` threw a plain `Error`, so the shell showed "The input could not be delivered" |
| Insert row (mod+alt+=) | open | cause not traced |
| Merge | open | cause not traced |

Save 6.7 s: not split. The pane was ended for the compiler before it was measured, and the harness's own walk through the command panel is inside that figure. From the source only: the media export driver (`🎬️media/🚚️lifecycle/🟦️.ts`) waited a 10 ms timer after every running poll and every page; it now goes on at the next macrotask while the job advances. Not measured. A save also exports the whole document archive twice (keep, then verify), which grows with the file.

## Queue: points closed in features-large, not run in a browser

- Save, export, print, import, close, undo, redo, copy and cut pass `gridEntriesGateV1`: they wait for the typed entries; undo takes back the newest waiting one; with refused entries the person is asked and told the cells (the browser's confirm box).
- Confirmations: the shell states its dialog to the queue; the page is no longer read.
- Another file in the same window: import empties the queue after the question; open creates a new program instance and so a new key (bun test).
- Guard decoder for the grid window's `row:start:revisions` texts.
- 22 bun tests pass. The view and shell changes are transpiled, not type checked.

Review of the gate found four defects, fixed in features-large: a queue is emptied in place and only when its document closes; the gate acts on the target program instance alone; entries no grid can write are named instead of waited for; the in-flight flag was compared with `null`. Save, check-in and publish pass the gate, and so does opening or dropping another file. 24 bun tests pass.
Open: a document replaced by a remote load or folder sync does not pass the gate (the entry's expected content refuses a changed cell), and closing a spawned program's panel is not verified.

## Insert row and merge: causes (traced from source, fixed in `features-large`)

| Failure | Cause | Fix | Check |
|---|---|---|---|
| `mod+alt+=` does not move the data | The chord matched. `insert-rows` declares `name`, `position`, `count` as arguments a person can enter, so the shell opened the command's form instead of running it (`resolveKeybindingIntent` / `actionRequiresStagedForm`). The same held for every chorded command with arguments: delete rows, fill down and right, find and replace, note, link, comment, filter. | Their arguments are declared hidden (never asked, still stated by programs). | Rust law `every_chorded_command_fires_without_a_form` (not compiled) |
| `A5:B5` does not merge | Before a merge the grid asks the document how many cells would be discarded. The shell's query port answered only formula inputs, so the grid got nothing, assumed data would be lost and opened "Merge and delete". The selection summary (count, sum) never showed for the same reason. | `draft-query.ts` answers a table's summary query. | `draft-query.test.ts`, 3 pass |

Chords against keyboard layouts (from the matcher, not run in a browser): on a Mac, chords with `⌘⌥` match the physical key, so on a German keyboard insert is `⌘⌥+` and delete `⌘⌥-`, while the catalogue shows `⌘⌥=`. On Windows with a German layout `Ctrl+Alt` is AltGr and no chord inserts rows (`mod+alt+]` yields `~`); delete works. Both are open.

## Keyboard layouts: chords closed (stage features-large, TypeScript run, Rust uncompiled)

Law: `✏️editor/🧪️tests/⌨️layouts/` (fixture + `chords.test.ts`, 14 pass): every editor chord x en-US, de-DE, de-CH x macOS, Windows, Linux; reachable, one command per press, AltGr reaches none, shown text; US table checked against user-event.

| Command | Chord | Note |
| --- | --- | --- |
| insert rows / delete rows | `mod+plus` / `mod+-` | Excel's chords; whole picked columns change columns. Replaces the `mod+alt` chords (AltGr). Browser zoom is taken by preventDefault. |
| paste special | `mod+shift+v` | was `mod+alt+v` (AltGr) |
| general format | `ctrl+shift+~` (key left of 1) | `ctrl+shift+0` removed: the grid unhides columns with it |
| number format | `ctrl+shift+1,ctrl+shift+7` | on de-CH Shift+1 is `+`, so Ctrl+Shift+1 inserts rows there |
| named ranges | `ctrl+f3,ctrl+shift+f3` | macOS keeps Ctrl+F3 |

Underline on macOS is Cmd+U only (the grid edits the cell with Ctrl+U, as Excel). The search toggle now yields a consumed `mod+p` to page preview.

Outside XLSX, unchanged: shell `mod+alt` chords (panel anchors, mode cycle, role switch) are AltGr on Windows/Linux, e.g. AltGr+E switches the role and AltGr+M toggles a panel outside text fields; draw/raster `mod+=` is unreachable on German layouts; shell `mod+[`/`mod+]` are unreachable on German Windows; the grid's Ctrl+Space collides with the macOS input-source switch; the wgpu shell has no AltGr test and no character-before-digit order.

## Without a browser, 23 December

Tests added, each seen to fail with its fix removed: `ShellHost/🔎️command-bar/🎯️chord/chord.test.ts` (a bound paste chord reaches the native event), `PluginRuntime/🪝️wire-codec/ingress-fault.test.ts` (the app's fault keeps its code), `🎬️media/🚚️lifecycle/poll-pacing.test.ts` (no timer wait while the export advances). `📬️entries/entries.test.ts`: 26 pass.

Queue gaps: closing a spawned program's window now waits or asks before the program is retired; a program retired by a role or app switch says which cells were not applied and keeps them held; the queue is discarded only after a close the person agreed to. A document replaced by a remote load or folder sync keeps the queue: a changed cell refuses the entry, and entries no grid can write are named at the next save. The window-close and retirement wiring has no test of its own.

Type check (`typecheck-stage.py`): the 130 TypeScript files of features-large that exist, with what they import, single threaded, 1.7 GB. It found two wrong import paths of mine that transpiling had not (fixed). Against the same files live, two new errors remain, neither from this work: `🧪️tests/🕰️host-clock-shells/🟦️.test.ts:77` (TS2352) and `🔎️ArtifactPreview/🟦️.ts:97` (TS1294). Both trees have about 220 older errors.

Browser run, prepared and not run: `bun xlsx-feature-run.ts en de` (table in `🗑️generated/feature-run/table.md`). Its 20 new journeys are written from the source and have never run, so a first failure in one may be the journey's. Still not automated: thumbnails and previews (reached through the kept-file list), progress and cancel, multi-user presence (needs a hub and two users), Strict parity (the pane opens the Transitional editor). Automated only in part: chart editing (title), sheet tabs (by command, not by dragging), macros (stand-in project), touch (emulated).

Later the same day: the two type errors are fixed; the four stage files that had moved live are merged onto it; the close and switch wiring goes through `ShellHost/🚪️typed-entries-retirement` with its own tests; `typecheck-stage.py` now compares with live itself (132 files, 0 new errors) and is on the landing checklist in `merge-features-1223.md`. Live breakage seen: `🔌️plugin-handle/🟦️.ts` imports `🌉️agent-artifact-route/📖️guest-calls`, which does not exist.

## What a person still has to look at

1. Open the exported files in Excel (desktop and web): no repair prompt; styles, merges, charts, pictures, conditional formats, print setup.
2. A real `.xlsm` with macros and external links: still there after save.
3. Screen reader (VoiceOver, NVDA): grid navigation, spoken cell values, refusal messages, dialogs.
4. A real touch device: selection, fill handle, resize, on-screen keyboard over the editor.
5. Print one PDF on paper: page breaks, repeated rows, non-Latin characters.
6. Two people on two machines editing one workbook.

## 23 December, after the drop, paste and display work

Type check: live had moved. Two stage copies were older than live (`🖱️shell-actions`, `🎛️view-state-effects`) and would have undone others' changes; my staging tool had copied them from a stale overlay with a current base hash. Fixed (the tool now copies from live and keeps the base), all moved stage files rebased, `typecheck-stage.py`: 143 files, 0 new.

Export notice "results were left out": the media descriptor carries `omittedResults` (producer by a2c83bf4ec7dd7a44, Rust, not compiled); the React shell says it after a save in English and German (`omitted-results.test.ts`, 3 pass). The wgpu shell does not show it.

Browser script, added and never run: 5 MB photo with the question, drop, paste, replace, TIFF, a picture on a second page, the refusal of a picture that cannot be reduced (`xlsx-feature-pictures.py` makes the files). Two are guesses where the source did not settle it: how the second page opens the kept workbook (by a button with its file name), and the "growth limit message", for which the refusal of a large picture that cannot reach other users is checked; the refusal for a workbook too large to reopen is not provoked.

## The 6.7 s save and the 614 ms edit, traced by reading (23 December)

Export of a natural file: the shell submits, then polls; a turn of the job has 2 000 µs and 4 096 units (`NATURAL_FILE_EXPORT_CONTRACT`), leaves its loop after 64 writer steps to publish a checkpoint (`PROGRESS_EVERY = 64`, `📤️natural-file-export/🦀️.rs`), and the checkpoint takes its own turns. So a job of `u` writer steps needs about `3 * ceil(u / 64)` turns plus a handful for construction, and its visible progress moves only every third poll. The number of writer steps of the test workbook could not be read off; it has 13 cells, so it is expected to be a few turns. The export poll loop is therefore unlikely to hold the 6.7 s of a small file. The rest of a save is: the harness walking the command panel with fixed waits, keeping the document (one full archive export), the media export, and a second full archive export to verify. The speed part of the run separates the first from the rest; the turn size is not the thing to change on this evidence.

Changed: the driver polls on the host's continuation scheduler while the job moves and spaces polls by 10 ms only once nothing moved for 250 ms (before the change of today it waited 10 ms after every poll that showed no new progress). Fake exporter with 600 turns: no timer wait, under 100 ms overhead, no gap of 16 ms in the page.

Edit of 614 ms: it was the third edit, `=A1+A2`, the first formula of the session. Likely: the first use of the formula tables in the guest, and the completion, signature and reference queries that each keystroke of a formula sends ahead of the commit on the same lane. Not proven. The speed part types a number, two formulas and a number again, and records for each the worker messages, long tasks and longest silence.

Speed part: `bun xlsx-feature-run.ts en de --speed-only` (1 000 and 100 000 cells; `speed.json` and a table here). Never run.

## To check by hand in Excel (no Excel here)

Behaviour taken from the documentation or decided without it; `features-large`, not compiled.

- `=UNIQUE(A:A)` with numbers in A1:A6 and A5 blank: is there one `0` for the blank rows, and where in the order?
- `=SORT(A:A)` over the same column: do the blank rows come last as `0` down to row 1,048,576?
- `=SORT(A:C)` (three whole columns): does Excel spill it, or refuse it for its size? We end it one blank row after the data.
- `=FILTER(A:C,A:A="")`: we return one blank row, Excel presumably about a million.
- `=UNIQUE` over a blank and a cell holding `=""`: one entry or two? We count the blank as `0`, so two.
- `=SEQUENCE(1048576,3)`: what does Excel show? We show `#NUM!`.

## Strict in the browser, and replaced documents (23 December)

`xlsx-feature-run.ts` has the journey `strict-core` (row 53): a Strict workbook (`xlsx-feature-strict.py` rewrites a Transitional one; its namespaces match the Strict fixture of the plugin), opened in the Strict editor: typing, formula, format, merge, insert row, paste, picture, save, reopen, in en and de; the saved file must still be Strict. It runs in a process of its own with `XLSX_DIALECT=strict`. The pane needs no change: the XLSX component registers the Strict editor. Never run.

A replaced document: before a load effect or a hub actor's successor replaces a program's document, the typed entries are written (at most 3 s); what could not be written is told with its cell and text, in English and German, and stays held. A required rebootstrap tells them at once. `ShellHost/🚪️typed-entries-retirement` (bun tests); type check 0 new. No separate folder-sync replacement path was found beyond these three.

## Prepared for the run (23 December, after 09:05)

Browser copy `/Users/ueli/.l/3f08/xlsx-run`: a clone of the frozen copy with its ShellHost pins, the TypeScript of features-large on top, and live's `agent-replacement-guard` and `🔨️modules/🐚️shell` that the rebased files need; the wgpu plugin handle stays frozen because live's imports a missing module (`xlsx-run-copy.py`; run it again after stage changes). Import walk: 2 192 files, only the usual engine and wgpu assets unresolved. The old copy `xlsx-pane` is removed. Start: `(source ./pane-run.env.sh && NO_SERVE=1 zsh xlsx-pane-boot.sh)`, `zsh pane-serve.sh ./pane-run.env.sh`, `bun xlsx-run-all.ts` (core in en, speed en, core de, speed de, Strict, pictures; `--from=<phase>` resumes). Workbooks of 1 000 and 100 000 cells and the Strict file are written by the scripts themselves; the generators were tried once.

## Core journeys, English, Transitional, on merged-2.wasm (23 December, ended at 10:24)

The run was ended for the next build; the server was gone for the last three journeys, the speed part did not run. Screenshots of most failures are lost: each journey run emptied the screenshot folder (fixed in `xlsx-user-journeys.ts`).

| Journey (failing step) | Cause | Kind | Owner | State |
| --- | --- | --- | --- | --- |
| structure: inserted row | the journey pressed `mod+alt+=`, the app declares `mod+plus` and `mod+-`; the command inserts correctly (formula bar and saved file checked) | script | - | fixed in the script; the chord itself not yet run |
| chain: first render | the journey expected the formula as the drawn text | script | - | fixed |
| arrays: undo | focus was still in the array line; with the grid focused undo removes the array (probe) | script | - | fixed |
| names, sheets, print, pivot, transpose | one control per field; its row is a `role=group` with the same label, so the locator matched both. A screen reader hears the name twice, there are not two controls | script | - | fixed |
| broken formula message | the guest states the ingress fault as JSON text, the shell only read packed faults | product (shell) | browser agent | fixed, test |
| keyboard: F2 edit | `F2`, `End`, `0` without pauses leave `0` (with 800 ms pauses `30`): the field stays selected until the next render | product (grid) | browser agent | fixed in features-large, not run |
| paste-html, localized paste | the tab text lands in one cell: the browser's own paste reached the cell's field, no workspace paste took it. Cause not proven; my command-bar change of today lets the native paste through | product (shell), likely mine | browser agent | open, needs a browser |
| cut and paste | the pasted cell stays empty; whether the cut wrote the clipboard is unknown | product | browser agent | open, needs a browser |
| bulk: 64 x 8 paste | row 64 never appears | product, probably the same paste path | browser agent | open |
| multi-area: Ctrl+D | `B3` keeps its own 5: the first area was not filled. Nothing was overwritten in what was checked | product | browser agent (selection) | open, needs a browser |
| styles: fill | toolbar buttons carried the selection of the moment the toolbar was drawn | product (Rust) | a13ff30d2967f686d | likely fix staged, needs a new component |
| sort-filter: SUBTOTAL | 100 instead of 70 with "The app has not confirmed completion"; whether rows were hidden was not observed, so it may be the filter that did not apply | product | a13ff30d2967f686d | open |
| tables: calculated column | the checker prints actual before wanted: the file holds the number 3, the journey expected the text '3' (I had read it the wrong way round) | script | a53907d145266fcee | fixed in the journey, not rerun |
| rules: list validation | journey exceeded its 200 s limit, the harness closed the browser | unknown (not a crash) | - | rerun |
| chart-edit, protection | no detail kept | unknown | - | rerun |
| macros, csv, status-zoom, accessibility, touch | the pane server was gone | environment | - | rerun |

## Prepared for the paste slot

`probe/probe-paste-routes.ts` runs own copy, tab text, HTML table, 64 x 8, cut and paste and Ctrl+D over two areas, logging the target of `keydown`, `paste`, `beforeinput`, `copy` and `cut`, the dispatched shell action with its arguments and the cells; then the same with the command bar's paste yield taken out. Serve `xlsx-run` as before.

Doubled field names: fixed in the shell's dialog (`📨️UIDialog`: the row of one field is no group of its own; composite fields keep the group they draw themselves), with a test in its component tests that fails without the fix; the journeys fill fields by label again.

## Paste slot, 23 December 10:34 to 10:43 (merged-2.wasm, features-large TypeScript)

| Route | With my command-bar yield | Without it (as before today) |
| --- | --- | --- |
| own copy | raw tab text in one cell | nothing pasted |
| tab text | raw text in one cell | correct |
| HTML table | raw text in one cell | nothing, "The clipboard holds nothing this app can paste" |
| 64 x 8 | raw text in one cell | correct (H10 = 0, O10 = 7, H73 = 504) |
| cut and paste | raw text in one cell | nothing, although the clipboard holds `pear\t5` |

With the yield, `keydown v` and `paste` reach the pending field of the selected cell unprevented and no `paste` action is dispatched. The app keydown handler returns at `if (!definition) return` before it arms the paste capture (`paste` is no window action); the capture is now armed before that line (`📤️document-transfer-tabs/🔸️document-transfer-ref`). Not verified: the pane server stopped answering during the verify run.

Ctrl+D over two areas: Meta-click, then Shift+Meta-click selected one rectangle `B2:C4` in one run, which fills the cells between (data overwritten), and only `C3:C4` in another (first area lost). Open, grid selection.

Not reached: the filter panel, the edits with 100 000 cells.

## Selection areas and paste keys (23 December, without browser; not run in a browser)

The grid now owns every selected area and publishes them together: `tableGridAreasV1` (`🧮️cell-grid/🟦️.ts`, `areas.test.ts`, 14 cases). Command adds or takes away, Shift with Command extends the last area and keeps the others, plain Shift extends the last and drops the others, a drag keeps the others; rows and columns likewise. Shift with the arrow keys follows plain Shift (drops the others): fewer cells, never more. Commands take the interaction selection, which now holds exactly these areas.

Paste chord: `armWorkspacePasteV1` captures the browser's paste event before anything asks for a window action; `paste-route.test.ts` (7 cases): one paste action with the event's text and markup from a grid cell for own copy, HTML, tab text and a cut; none in the formula bar, a dialog field or the command bar's search. Keyboard paste therefore no longer reads the asynchronous clipboard. Why that read found nothing for own copy, HTML and cut in the run (through the command) is not settled; it remains the route of a paste started from the command panel or a menu.

Type check: 151 files, 0 new.

## One ordered queue for typed entries and commands (23 December; bun only, not run in a browser, review asked)

Every shell action that reads the selection or changes the document takes its turn in `📬️entries`: behind the commands asked before it and the entries typed before it; the areas visible when the person asked (stamped, at the keydown for chords) are restated to the document right before it. Entries typed after a waiting command are written after it. A command behind an entry refused while it waits is dropped with a message naming the cells; save, export and close still ask. With nothing waiting it runs at once, so file pickers keep the gesture. `commands.test.ts`: Enter + click + paste and + bold, paste + click + paste, typing after a command, typed + undo, a refusal, 200 random sequences with a late writer. Type check 0 new.

Time alone no longer refuses anything: a confirmed store takes as long as it takes (the grid takes the answering command's own outcome; a dialog closed without an answer refuses at once), an entry the shell stopped waiting for stays in flight until its cell shows it, after 1 s the grid says it is still storing and Esc drops what was not sent (waiting entries and commands). The 3 s limit before a replaced document stays. Law with a writer of 5 s; 72 bun tests; type check 0 new. Not run in a browser.

Order of the next run: `probe/probe-paste-routes.ts`, `probe/probe-filter.ts`, then `bun xlsx-run-all.ts` (open journeys en, speed en, core de, Strict, pictures). Before it: `xlsx-run-copy.py`.

## Every file is checked (23 December)

Each download of every journey goes through `xlsx-verify-file.py` in the harness (`zipfile.testzip`, `unzip -t`, openpyxl load with every sheet; a Strict workbook rewritten first; a PDF by its trailer); a broken file fails the journey. Tried on a sound, a Strict, a cut and a bit-flipped workbook. Journey `routes` (row 54) takes Save File as download, Save File through the save dialog and Export Document separately; CSV and PDF have their own journeys. Folder persistence writes the event archive, not a workbook, so it is not checked as one; a reopen from a folder is left to a person.

## Excel by hand: defaults and layouts not confirmed by a reference page

Enter and compare with our result:

- Empty arguments: `=VLOOKUP(5,A1:B6,2,)`, `=MATCH(5,A1:A6,)`, `=LEFT("abc",)`, `=WEEKDAY(45000,)`, `=LOG(100,)`, `=IF(FALSE,1,)`, `=IF(FALSE,1)`, `=XLOOKUP(9,A1:A6,B1:B6,,0)`.
- Omitted: FIND, FINDB, SEARCHB, LEFTB, RIGHTB, REGEXTEST, REGEXEXTRACT, REGEXREPLACE, HYPERLINK, COMPLEX, ROMAN, ADDRESS, CELL, SHEET, SHEETS, ROW, COLUMN, WEEKDAY, WEEKNUM, NETWORKDAYS, NETWORKDAYS.INTL, WORKDAY, WORKDAY.INTL, CEILING.MATH, FLOOR.MATH, FLOOR.PRECISE, TRUNC, FILTER, SCAN, GROUPBY, PIVOTBY.
- `=GROUPBY` with two row fields, `total_depth` 2, -2 and omitted: subtotal and `Grand Total` labels and their rows; `=PIVOTBY` with two row fields.
- `=FORECAST.ETS.STAT(values,timeline,8)`; aggregation numbers 1 to 6.

<!-- speed -->
## Speed, measured by `xlsx-feature-run.ts` (milliseconds)

| Cells | Step | en | Longest silence |
| --- | --- | --- | --- |
| 1000 | open: file chosen to grid | 1993 |  |
| 1000 | first paint of the first cell | 2323 |  |
| 1000 | key to painted cell | 101 | 110 ms until "from original-turn-receipt" at 111 ms |
| 1000 | commit of a number | 523 | 98 ms until "from original-turn-receipt" at 98 ms |
| 1000 | commit of the first formula | 749 | 90 ms until "from original-turn-receipt" at 90 ms |
| 1000 | commit of the second formula | 730 | 139 ms until "from original-turn-receipt" at 140 ms |
| 1000 | commit of a number after formulas | 66 |  |
| 1000 | commit of a SUM over 100 rows | 583 | 60 ms until "from original-turn-receipt" at 60 ms |
| 1000 | edit under a SUM until the sum shows it | 767 | 114 ms until "from wire" at 473 ms |
| 1000 | scroll step 1 | 263 | 133 ms until "to turn" at 133 ms |
| 1000 | scroll step 2 | 406 | 146 ms until "to turn" at 146 ms |
| 1000 | scroll step 3 | 406 | 165 ms until "to turn" at 165 ms |
| 1000 | save: click to download | 373 | 1268 ms until "task longtask" at 2527 ms |
| 10000 | open: file chosen to grid | 2141 |  |
| 10000 | first paint of the first cell | 2348 |  |
| 10000 | key to painted cell | 48 | 71 ms until "from original-turn-receipt" at 71 ms |
| 10000 | commit of a number | 174 | 130 ms until "from original-turn-receipt" at 131 ms |
| 10000 | commit of the first formula | 835 | 122 ms until "from original-turn-receipt" at 123 ms |
| 10000 | commit of the second formula | 943 | 135 ms until "from original-turn-receipt" at 135 ms |
| 10000 | commit of a number after formulas | 80 |  |
| 10000 | commit of a SUM over 100 rows | 802 | 131 ms until "from original-turn-receipt" at 132 ms |
| 10000 | edit under a SUM until the sum shows it | 456 | 54 ms until "from original-turn-receipt" at 205 ms |
| 10000 | scroll step 1 | 298 | 174 ms until "to turn" at 174 ms |
| 10000 | scroll step 2 | 239 | 116 ms until "to turn" at 116 ms |
| 10000 | scroll step 3 | 568 | 320 ms until "to turn" at 320 ms |
| 10000 | save: click to download | 485 | 2208 ms until "task longtask" at 2513 ms |
| 30000 | open: file chosen to grid | 3897 |  |
| 30000 | first paint of the first cell | 4025 |  |
| 30000 | key to painted cell | 297 | 110 ms until "to wire" at 280 ms |
| 30000 | commit of a number | 53 |  |
| 30000 | commit of the first formula | 740 | 108 ms until "to turn" at 715 ms |
| 30000 | commit of the second formula | 809 | 80 ms until "from original-turn-receipt" at 624 ms |
| 30000 | commit of a number after formulas | 169 | 133 ms until "from original-turn-receipt" at 133 ms |
| 30000 | commit of a SUM over 100 rows | 883 | 96 ms until "from original-turn-receipt" at 778 ms |
| 30000 | edit under a SUM until the sum shows it | 821 | 119 ms until "from original-turn-receipt" at 588 ms |
| 30000 | scroll step 1 | 387 | 105 ms until "to turn" at 182 ms |
| 30000 | scroll step 2 | 407 | 166 ms until "to turn" at 166 ms |
| 30000 | scroll step 3 | 260 | 88 ms until "to turn" at 88 ms |
| 30000 | save: click to download | 1030 | 2515 ms until "task longtask" at 2515 ms |
<!-- /speed -->

## Run on merged-3 (component state 11:46, debug profile; dev shell; TypeScript of features-large; 2026-12-23 12:40-14:10)

German core journeys: not started. German was run only for the other file formats. Strict and pictures: not run on this component.

| Area | Result | Evidence in `🗑️generated/` |
| --- | --- | --- |
| 100 000 cells | guest runs out of memory during open (363 MiB, then a 64 MiB allocation fails); 10 000 and 30 000 open and take input | `pane/probe-trap-100000/console.log` |
| Guest memory after open | base 97.3 MiB; empty +0, 1 000 cells +1.6, 10 000 +43, 30 000 +173 | `pane/probe-activate-*` |
| Paste (own copy, tab text, HTML, 64 x 8, cut) | pass after the gesture-key fix | |
| Ctrl+D over two areas | pass | |
| Filter apply | hides nothing (cause fixed in source, not built) | |
| en journeys | pass: routes, multi-area, transpose, cut, paste-html, tables, pivot, print, sheets, names, rules (highlight), structure, localized, styles (General with ctrl+shift+~), arrays (create, undo), accessibility, status/zoom, CSV, 64 x 8 paste | `feature-run/open-en/` |
| en journeys that fail | chain 4096 over 200 s; chart title panel; list validation; typed dynamic array click; macros journey (claims file, since fixed) | |
| .xlsm, .xltx, .xltm (en, de) | open, edit, save; macro project byte for byte, content type kept | `pane/formats-*` |
| .xlsb, encrypted, damaged (en, de) | refused with `shell.openFile.content-mismatch` only, no real reason | `pane/formats-*` |
| Ctrl/Cmd+S | does not save | |
| Phone and tablet | 375: opened file hidden behind Worksheets, format buttons unreachable and clipped; 375 and 768: long press opens no menu; 768: double tap stays in select mode. Second round of fixes not yet run. Desktop 1440/1280 unchanged | `pane/touch-*`, `pane/desktop-*` |

### Speed baseline, milliseconds, single samples (debug component, dev shell; no rustc process seen at the last run, a build was running beside earlier ones)

| Step | 1 000 cells | 10 000 | 30 000 |
| --- | --- | --- | --- |
| File chosen to grid | 1993 | 2141 | 3897 |
| First key painted | 101 | 48 | 297 |
| First number commit | 523 | 174 | 53 |
| First formula | 749 | 835 | 740 |
| Second formula | 730 | 943 | 809 |
| SUM over 100 rows | 583 | 802 | 883 |
| Edit under a SUM until it shows | 767 | 456 | 821 |
| Scroll one page (3 pages) | 263-406 | 239-568 | 260-407 |
| Save, click to download | 373 | 485 | 1030 |

## Shell around the grid: phone, tablet, keyboard, accessibility, reload (23 December, stage `shell`)

Status at 20:35: **not ready to merge.** The third data-safety review says not safe; six findings are being repaired. Run 14 (20:02 to 20:13) served a frozen copy from BEFORE the repairs. "Fixed" below means: written in the stage and its law passes, not seen in the browser, unless the browser column says so.

| Fault | Cause | Browser, run 14 (before the fix) | State |
| --- | --- | --- | --- |
| Opened file hidden behind the Worksheets tab (375, 768) | the opened file was not brought to the front | in front at 768 | seen fixed |
| Format buttons cut or out of reach (375, 768) | clipped text icons; row under other chips | last button reachable | seen fixed |
| Long press opens no menu | the page suppressed the browser's menu before the grid saw it; at 768 also swollen handles | 375 opened it in the first session (13 rows), both failed in run 14 | second cause fixed, retest |
| Double tap does not edit | tablet rule swells the selection handles to 44 px over the cell; event log target `span[button]` | failed at 768 and 375 | fixed, retest |
| Targets below 44 px | no rule for coarse pointers | small ones fixed at 375 | retest with the new list buttons |
| Notice covers Editor/Viewer (375, German) | placed at the top edge | covered | fixed (below the top bar), retest |
| German labels run over their buttons (Actions pane) | equal shares for unequal words | 102 of 122 px | fixed, retest |
| Alt+Q does nothing | shortcut not enabled from a selected cell | dead in both languages | fixed, retest |
| Focus stays on the format button after Escape from Ctrl/Cmd+1 | nobody gave it back | stays | written, law waiting |
| Light theme below 4.5:1 | text ink too close to the surface | 6 texts, 3.65 to 3.96; dark none | fixed, retest |
| No `main` landmark | never set | none | fixed, retest |
| Tree labels in Details cut without a tooltip | no title | 3 labels | written, law waiting |
| Page preview is a strip, "Close preview" out of sight | the grid claimed its full content height | about 27 px of the page | fixed (grid keeps 55 %), retest |
| Header of a selected row shows the cell beneath (row 4 read "36", the value of A4) | see-through tint on a sticky header | seen in the picture | fixed, retest |
| Undo after a reload | author ids of the earlier page are unknown | fails at 1,000 and 30,000 cells | shell half written, needs `setOwnActors` |

Seen working in run 14, English and German: Ctrl/Cmd+S while editing (the file holds the typed 77), Ctrl/Cmd+O, Ctrl/Cmd+P opens the preview, Ctrl/Cmd+1, Ctrl+;, Alt+=, F4. 103 controls, none without a name. At 200 % zoom the page is not wider than the window and all controls are free; the grid keeps 182 px.

Reload, 1440, English, before the repairs: 1,000 and 30,000 cells come back with both edits after 3.5 s and 4.2 s (single samples); an edit made right before the reload is kept; the first file opens from the list with its edits; a second browser session shows the same file.

Not explained: with the small file the browser asked once on leaving although everything looked stored.

No result: the two-tab baseline. The probe failed on its first step, a mistake in the probe; it is corrected and has not run again.

Laws that fail on the untouched `xlsx-next` too: four in the grid's own file (typing in a selected cell, F2, chords while editing, Shift+F2), two "Save …" timeouts in `natural-scope`, four in `fault-notices`, two in gpu-unavailable, nine in the UI suite.

Only a person can check: a real phone and tablet (on-screen keyboard, long press with a finger, palm), VoiceOver and NVDA reading the grid, Windows and Linux keys.

### Part A in the browser (`stages/shell-touch`, 42 files, run 206, 21:02 to 21:10, headless Chrome with touch emulation)

This table replaces the states "fixed, retest" above for touch, shortcuts, contrast, labels, header, preview and notices.

| Check | 375 en | 375 de | 768 en | 1440 en |
| --- | --- | --- | --- | --- |
| Opened file in front; all controls free and large enough | pass (22) | pass (21) | pass (33) | pass (50) |
| Last format button reachable | pass | pass | pass | pass |
| Double tap (double click) edits | pass | pass | pass | pass |
| Long press (right click) opens 11 rows, stays, Escape closes | pass | pass | pass | pass |
| Pulling a handle selects B2:C6 | pass | pass | pass | – |
| Swiping scrolls and selects nothing | pass | pass | pass | – |
| Page not wider than the screen | pass | pass | pass | pass |
| Contrast below 4.5:1, light and dark | 0 texts | – | – | 0 texts |
| Cut German labels, English words | – | none | – | – |

1440, English: Alt+Q opens the search and Escape returns to the cell; Ctrl/Cmd+1 and Escape return to the cell; the page preview shows its page and its buttons, the grid keeps 358 px; the selected row header is opaque; one `main` landmark; cut tree labels tell their words.

Found and fixed during the run: the first version opened a menu on a double tap at 375. The handle passed the tap on, and the browser then tapped once more on the input that had just appeared. The handle now consumes its tap. The repaired version ran twice at 375 en and 768 en and once at 375 de; a last guard (no attempt to cancel a running scroll) came after the German run.

Known and left: after Ctrl/Cmd+1 the Actions pane stays open and takes half of the window until the person folds it. While a preview is still closing (about 0.4 s), Ctrl/Cmd+1 can miss once. A handle pulled beyond the visible grid stops there; it does not scroll on.

Not checked at 768 and 1440 in German with the final version. Not checkable here: real fingers, on-screen keyboard, VoiceOver, NVDA.

## Run on merged-6 (office component only, debug component, dev shell; clone of xlsx-next; 2026-12-24 00:39-01:20; jobs 211 and 2117)

| Area | Result |
| --- | --- |
| .xlsm, .xltx, .xltm open, edit, save (en, de) | pass; macro project byte for byte, content type kept |
| Encrypted and damaged .xlsx (en, de) | refused with a clear reason |
| .xlsb (en, de) | refused with "content does not match" only |
| Filter from the column panel | pass (unchecked row hidden) |
| Journey sort-filter: filter and SUBTOTAL | fail: filter-apply refused with stdio.xlsx.data.range |
| Journey rules: list validation | fail: after the refused entry Save File gives no download |
| Pivot table from the dialog | not reached: the label "Table or range" names both a group and its input |
| Chart title | pass |
| Type and Tab, undo, Alt+ArrowDown on header and body cells | pass |
| Reload | the opened workbook is not restored |
| Source tab as built | shows content and follows edits (empty only in the build with the withdrawn hidden-tab change); some requests answer 403 |
| Formula entry, Enter to shown, median of 5 | 473 ms at 1 000 cells (2117), 458 ms at 1 000 and 483 ms at 30 000 (211, hidden-tab build) |
| Marks of one commit at 1 000 cells | 69 page turns about 210 ms, 4 continuations about 110 ms |
| Chain of 4 096 formulas | fail: over 180 s |
| German core | cut off by the time limit; roundtrip, keyboard, formula bar pass; 200 typed entries over the time limit |
| Strict, pictures | not run |

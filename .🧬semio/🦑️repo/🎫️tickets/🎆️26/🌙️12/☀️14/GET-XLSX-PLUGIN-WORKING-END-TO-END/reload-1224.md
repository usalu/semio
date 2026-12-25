# 🔁️ Reload persistence, undo after reload, delete from this device (2026-12-24)

Stage `/Users/ueli/.l/3f08/xlsx-work/stages/reload-merge` (161 files): `stages/shell-reload`, `delete-document` and `own-actors` merged on `xlsx-next`, plus the fixes below. `merge.py` + `resolve.py` rebuild the first merge, `apply.py` wrote the stage into `features-large` and `xlsx-next`: 161 files, identical, no other worker's edit in any of them (131 new to `features-large`).

## The static site has no persistence in the overlay

`xlsx-next` and the site copy `xlsx-site` set the data folder only from `VITE_S_DATA_DIR`, which the site build leaves empty: nothing is stored, so a reload loses everything. The browser data folder (`🏪️store/👷️worker/📁️folder/🌐️browser`, `🏛️ShellHost/🗃️browser-documents`) exists only in the live tree (other workers, 24 December) and is in no stage. Until the overlay is rebased on it, the static site cannot meet "never loses work". Everything below works with the folder of the dev server.

A dry three-way merge of this stage with live (line endings normalised): 101 files unchanged in live, 36 merge cleanly, 24 conflict (close-document, the transfer scope, the folder write, files dialog, backbone vite plugin, event log among them). The landing has to merge these by hand.

On the static site "Delete from this device" would be refused ("could not be read"): the browser folder has no `DELETE` route and the shell reads the stored version by `fetch`. Nothing is lost; live's browser documents bring their own removal.

## Done

| Point | Change |
| --- | --- |
| Typed text, app switch and plugin reload | Every program retirement asks about or writes typed entries first (`requestProgramRetirement`), and its last check runs in the same step as the replacement. A kept switch ends the unused successor. Typed entries are ended for every retirement, so none stay stranded and keep the leave question up. The spawned-panel close no longer asks itself. |
| Typed text, blur after sealing | A page-wide typed mark (`gridEntriesTypedMarkV1`) moves with every draft, send and grid entry: text sent into a sealed program refuses the replacement, though nothing is registered any more. The refused draft stays in its field. |
| Restore after reload | Part B of the shell stage (open set, autosave, restore), unchanged; its reload-sequence laws pass. |
| Leave question | Decided at the moment of leaving instead of at the last render (history rows and attachments change without a render). This is the likely cause of the one question seen with everything stored; it was not reproduced. |
| Undo after reload | `own-actors`, merged. |
| Delete from this device | The Files dialog offers it beside Remove, asks ("cannot be undone"), and names each of the nine refusals in English and German. The page and the worker now hold one and the same document lock name. |
| Folder removed by something else | The merge had two answers to the same case; the one that tells the person is kept. |
| Unused shared strings (follow-up 4) | Fixed: only strings a cell named are recorded; new or changed entries of an edited source stay. Law in the sheets crate. |
| Save and revision (follow-up 10) | Fixed: the segmented download is released only while the document still has the revision the save started on (`beforeDelivery`), otherwise the save runs again. No law of its own. |

## Found by the type check and fixed

- Part B never passed `keepsWorkRef` and `keptItsWorkRef` on to the shell core: the close-document phase would have failed at the first render. The hook laws use a stand-in core and could not see it.
- A save with a draft that cannot be sent would have failed in the command gate (the question was `null` there).
- A duplicate import and two syntax forms the compiler setting forbids.

## Checks

- Type check (`typecheck-stage.py`, 75 TypeScript files against `xlsx-next` before the merge): 208 errors with the stage, 214 without, 1 reported as new, which is the known `workflows` mismatch of `artifact-opening/catalog` (follow-up 14) under another path.
- Bun laws: 14 files pass (open set 83, own actors 22 + 21, handover 12, page 15, deletion 13 + 1 + 10, folder conflict 11, wire 4, typed-entries retirement 9); history invariants pass.
- Vitest: all suites of the stage and of touched modules pass except failures that are the same on the base files: 15 "Save" laws of natural-scope, 2 of ChromePanels, 1 of surface-document, 7 of app-channel-codec (file URL harness), 2 of the replication corpus oracles.
- Native laws: **not run yet.** Job `queue/30-reload-native.sh` (own-actors, delete-document twin, sheets law) is queued behind the site, browser and calculation jobs; result in `logs/30-reload-native.log` and `logs/queue.txt`. The Rust of this stage (own-actors, delete-document, shared strings) is therefore neither compiled nor tested.

## Open

- Rebase on live's browser data folder (above), then a browser run.
- Closing with save / discard / cancel was never started (`stages/shell-reload/OPEN.md`).
- Fourth review of part B and of these fixes by an agent that did not write them.
- A hot plugin reload now asks the person when a typed entry cannot be written.

## Only a browser run with the new component can show

Restore of the opened workbook with its last edit in the real page; undo after a reload (needs `setOwnActors` in the component); whether the leave question still appears with everything stored; Delete from this device against the real folder route and two tabs; save during a running calculation.

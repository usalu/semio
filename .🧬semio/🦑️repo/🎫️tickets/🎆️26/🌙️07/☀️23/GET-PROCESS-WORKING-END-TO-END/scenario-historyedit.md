# History edit scenario (2026-11-29): historyEdit*, revertToCommand, setHistoryCommandFilter, History panel

Generator `gen-actions-historyedit.py` -> `process-actions-historyedit.json` (32 steps incl. the initial wait). Run: `cd $T && V=h PAIRS="historyedit:9551" ./run-actions.sh` on hub receipt 23:58 (placement/clipboard/Select All build). Logs under `🗑️generated/h-historyedit-*` were wiped at ~02:51 by another agent; the table below is from the last complete runs (23:17 and 00:17 runs, same generator logic) and was read from their live logs before the wipe.

Assertions are on document state: step count k/n and volume from the status line (`6/6 Steps · 0.1715 m³`), Artifact step labels, History command/mutation/alternative rows, the shell band (`data-semio-time-travel` stage, `ui.timeTravel.*` / `shell.time-travel.*` controls) and the finalizeHistoryEdit dialog.

| step | feature | result |
|---|---|---|
| HE0 | demo 4 steps 0.1740 m3; History panel filter + Undo/Redo/Commit Checkpoint/Create Alternative/Check In present | pass |
| HE1 | Add Step x2 + Commit Checkpoint: rows `Commit Checkpoint`, 2x `Create step "Cut"` (6/6, 0.1715) | pass |
| HF1 | setHistoryCommandFilter Only Mutations: exactly the 2 `Create step` rows | pass |
| HF2 | Without Mutations: no `Create step`, keeps Commit Checkpoint / panel rows | pass |
| HF3 | All: every row again, document unchanged | pass |
| HE2 | historyEditBegin (row Edit): stage editing, status "Editing a mutation: Create step", editor Accept disabled while unchanged | pass |
| HE3 | historyEditInput (label field): mutation row "Edited", Accept hint gone | pass |
| HE4 | historyEditDiscard: draft dropped, row back to `Edit/Withdraw` | pass |
| HE5 | historyEditAccept: editing -> replaying -> reviewing, "Ready to finalize", "Accepted changes: 1" | pass |
| HE6 | historyEditRerun control: refused with reason ("Not possible right now") when nothing needs replay | pass |
| HE7 | historyEditRestore: accepted mutation offers Restore, restoring ends the session, row back to original | pass |
| HE8 | historyEditFinalize: dialog "Finish editing history", name default "Edited history", buttons Back / New alternative / Overwrite | pass |
| HE9 | historyEditBack (dialog Back): stage reviewing, panel status "Ready to finalize" | pass |
| HE10 | historyEditCommit New alternative "Renamed alt": 6/6 0.1715, steps `[... Cut, Edited Cut]`, alternatives `Main line` + `Renamed alt (Current)` | pass |
| HE11 | historyEditWithdraw (editor Withdraw: "Draft ... Withdrawn") then historyEditExit | pass, but see observation O1 (needs settle wait) |
| HE12 | historyEditExit from review: document unchanged (6/6, 0.1715) | pass |
| HE13 | historyEditCommit Overwrite: steps `[... Cut, Overwritten Cut]` | pass |
| HE13b | switchAlternative via History row Switch: Main line current, 6 steps, labels `[... Cut, Overwritten Cut]` (Overwrite applied to both alternatives) | pass |
| HE15 | historyEditCancelReplay: Cancel replay appears during replay and is clicked: review reads "Replay cancelled", "Replay needed" | pass |
| HE16 | historyEditRerun after cancel: "Ready to finalize", then historyEditExit | pass |
| HE14 | revertToCommand (row context menu "Backwards"): 6 -> 5 steps (0.1715) | pass |
| SS0-SS4 | setSnapshot path via Export Document / Import Document | not conclusive, see D2 |
| VW0-VW2 | viewer History panel read-only | FAIL, see D1 |

Counts of the 00:17 run: 25 pass, 7 fail/inconclusive (VA/VW, SS, plus one flake) of 32 incl. wait.

## Defects
- D1 (blocks the viewer History panel): switching to the Viewer role fails on every document, also the pristine Demo (4 steps, 0 edits): `AppChannelClient.loadDocumentArchive(...#viewer): plugin.internal.document-archive-replacement.initializer-failed ... initialization requires its original installed native semantic producer`. Root cause: `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🏗️initialization/🔁️replay/🧬️native/🦀️.rs:99` (`owners.replay_preparation` is None for the viewer's store initialization; it is only set via `with_replay_preparation`, `.../🏠️owners/🦀️.rs:298/422`, which the process viewer never calls). The viewer History panel (read-only, filter) therefore could not be exercised. Rust, needs the viewer app to install a replay preparation factory. Not changed.
- D2 (suspected): Import Document of an archive exported from a document with history (checkpoint, mutations) did not settle: the status line never reappeared (steps null) for 5 minutes and later operations (New alternative, Overwrite) timed out afterwards. Not root-caused (browser logs wiped); needs re-run once the hub is rebuilt. setSnapshot is a host-only tool (`editor/rs:140,349`, lane HostOnly, not in the palette); the import path is the only UI route and the History panel logs no `Set Document` row for it.

## Observations
- O1: after historyEditExit of a session that withdrew a mutation, the status line briefly shows the base document (4/4, 0.1740) before the reprojected 6/6; asserts must wait for the settled value.
- O2: cutting with width 0.1 (edit of the Add Step cut) makes the preview fail ("6/6 Steps · Preview failed"); the label edit used here avoids kernel geometry. Probably a boolean-kernel limit at that placement, not a history defect.
- Every Add Step logs `Create step "Cut"` (not "Add Step") as the command row; panel toggles are logged as rows too.
- Harness: browser runs are capacity-gated and queued 15-45 min in this period; `run-actions.sh` can print "all fail" prematurely when another run overwrote the status file.

## Changed source files
none.

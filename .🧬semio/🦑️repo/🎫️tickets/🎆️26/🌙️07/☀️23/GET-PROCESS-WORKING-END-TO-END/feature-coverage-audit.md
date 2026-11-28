# Process plugin feature coverage audit (2026-11-28)

Read-only audit. Sources: component schema `SCH`, editor impl `EDT`, extension schemas `EXT`, scenario JSON and results in this ticket. Last-known results come from the run reports in `🗑️generated` (`*-report.json`, `*-actions-status.txt`).

Path aliases:

- `SCH` = `🌎️hub/🧩️compositions/🏭️process/🧩️component/🔣️.json` (apps[0] = editor `s.process.process3d@1/*#editor`, apps[1] = viewer `#viewer`)
- `EDT` = `✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs` (action dispatch; command modules in `…/✏️editor/🎮️commands/`)
- `EXT` = `✏️s/🔌️plugins/🏭️process/🧩️extensions/` (per-extension `🧩️component/🔣️.json`, topic `process.machines`)
- The plugin-level `✏️s/🔌️plugins/🏭️process/🎮️commands/` holds only `📌️.empty.md`: no feature declared there.

Scenario tags: `w-panels` = process-actions-panels.json (P), `r2-docs` = process-actions-docs.json (D), `x-steps-steps` = process-actions-steps.json (A, K), `x-history-history` = process-actions-history.json (H, S, B), `x-viewer-viewer` = process-actions-viewer.json (V), `x-transfer-transfer` = process-actions-transfer.json (X, F, Z), `p1-place` = process-actions-place.json (PL).

## Scenario freshness

| tag | scenario | ran/expected | passed | scenario sha matches file now | note |
|---|---|---|---|---|---|
| w-panels | process-actions-panels.json | 13/13 | yes | yes | |
| r2-docs | process-actions-docs.json | 25/25 | yes | yes | supersedes w2-docs (sha stale) |
| x-steps-steps | process-actions-steps.json | 40/40 | yes | **no** | file edited 11:49, run 11:33; steps A/K results are for an older revision, re-run needed. Scenario has 40 entries, earlier notes said 41 |
| x-history-history | process-actions-history.json | 22/25 | no | yes | B1, B2, B3 fail |
| x-viewer-viewer | process-actions-viewer.json | 12/16 | no | yes | V11-V14 fail |
| x-transfer-transfer | process-actions-transfer.json | 22/23 | no | yes | Foversized-b fails |
| p1-place | process-actions-place.json | PL0-PL4 ok, PL5 fail, PL6-PL7 not reached | no | yes | run 06:24, before the placement fix; not re-run in browser |
| base-interactions, base-role-cycle, base-cancel-load | process-interactions.json, process-role-cycle.json, process-cancel-load.json | n/a | no verdict | n/a | probes with observations only, no assertions |

Scenario results 'pass' in the table mean the assertion passed in that last run. Diagnostic scenarios (process-actions-open, process-actions-transferdiag, process-*-probe, process-explore*, process-diag*) are not counted as coverage.

## Feature table

| # | Feature | Where declared (file) | Scenario + step id | Last known result | Notes |
|---|---|---|---|---|---|
| 1 | Action `addStep` (editor) | SCH apps[0].actions; impl EDT | steps A4-A7 | pass | Add Step; undo/redo checked |
| 2 | Action `placeCapability` (editor) | SCH apps[0].actions; impl EDT | place PL2-PL5 | fail | PL5 times out on guest panic 'ordered-map root must be explicitly retired' (06:24 run, pre-fix); fix in placement-panic.md not re-run in browser |
| 3 | Action `setStock` (editor) | SCH apps[0].actions; impl EDT | docs D1-D2; transfer X7, X10, X13, X16 | pass | Box, Cylinder, Sphere asserted; workshop kept |
| 4 | Action `setActiveExample` (editor) | SCH apps[0].actions; impl EDT | docs D3-D9, D10-D21 | pass | all options and navbar picker |
| 5 | Action `removeSelectedStep` (editor) | SCH apps[0].actions; impl EDT | steps A14-A15; Delete A28-A30 | pass | Remove Selected Step button and Delete key |
| 6 | Action `exportModel` (editor) | SCH apps[0].actions; impl EDT | transfer X1-X4, X8 | pass | STEP, OBJ, STL, GLB bytes and format checked |
| 7 | Action `loadModelRequest` (editor) | SCH apps[0].actions; impl EDT | transfer X14-X15, Foversized-a, Fgarbage-a | fail | picker opens; oversized file gives no notice (Foversized-b) |
| 8 | Action `setSnapshot` (editor) | SCH apps[0].actions; impl EDT | none | uncovered | palette-hidden host action |
| 9 | Action `addWorkshopMachine` (editor) | SCH apps[0].actions; impl EDT | panels P3 | pass | install Waterjet, Chop Saw, Diamond Saw from Workshop rows |
| 10 | Action `removeWorkshopMachine` (editor) | SCH apps[0].actions; impl EDT | panels P6-P10 | pass | context menu Remove on Waterjet |
| 11 | Action `updateWorkshopMachine` (editor) | SCH apps[0].actions; impl EDT | none | uncovered |  |
| 12 | Action `importModelFile` (editor) | SCH apps[0].actions; impl EDT | transfer X15, Fgarbage-b; Foversized-b | fail | STEP import and garbage refusal pass; oversized refusal missing |
| 13 | Action `removeStep` (editor) | SCH apps[0].actions; impl EDT | steps A11-A12 | pass | row context menu Remove, then Undo |
| 14 | Action `moveStep` (editor) | SCH apps[0].actions; impl EDT | steps A21-A22 | pass | Inspection Move Later/Earlier |
| 15 | Action `dropStep` (editor) | SCH apps[0].actions; impl EDT | none | uncovered | only unit test timeline-drop |
| 16 | Action `updateStep` (editor) | SCH apps[0].actions; impl EDT | steps A18-A20 | pass | Width edit changes volume; label rename |
| 17 | Action `setStepEnabled` (editor) | SCH apps[0].actions; impl EDT | steps A9-A10 | pass | eye toggle |
| 18 | Action `patchInspector` (editor) | SCH apps[0].actions; impl EDT | steps A17-A20 | pass | Inspection field edits |
| 19 | Action `worldPointerDown` (editor) | SCH apps[0].actions; impl EDT | steps S3-S4, S7 (history); place PL4 | pass | viewport click picks stock; placement commit part of failing PL |
| 20 | Action `worldPointerMove` (editor) | SCH apps[0].actions; impl EDT | none (hover only as precondition in history B1, failing) | uncovered |  |
| 21 | Action `worldFaceDragEnd` (editor) | SCH apps[0].actions; impl EDT | none | uncovered |  |
| 22 | Action `setCursor` (editor) | SCH apps[0].actions; impl EDT | steps A2-A3 (stepper, indirect) | pass | stepper dispatch not confirmed |
| 23 | Action `stepCursor` (editor) | SCH apps[0].actions; impl EDT | steps A2-A3 (indirect) | pass | generic step; dispatch not confirmed |
| 24 | Action `stepCursorBack` (editor) | SCH apps[0].actions; impl EDT | steps K1-K2, A2 | pass | via [ key and stepper |
| 25 | Action `stepCursorForward` (editor) | SCH apps[0].actions; impl EDT | steps K3-K4, A3 | pass | via ] key and stepper |
| 26 | Action `engagementSubmit` (editor) | SCH apps[0].actions; impl EDT | none (only indirect in place PL4, failing) | uncovered |  |
| 27 | Action `engagementInput` (editor) | SCH apps[0].actions; impl EDT | none | uncovered |  |
| 28 | Action `engagementAbort` (editor) | SCH apps[0].actions; impl EDT | steps A35-A36 (Escape) | pass | weak: only app alive and document unchanged |
| 29 | Action `setCamera` (editor) | SCH apps[0].actions; impl EDT | none | uncovered | camera fixture unit tests only |
| 30 | Action `toggleSun` (editor) | SCH apps[0].actions; impl EDT | none | uncovered |  |
| 31 | Action `setSunAzimuth` (editor) | SCH apps[0].actions; impl EDT | none | uncovered |  |
| 32 | Action `setSunElevation` (editor) | SCH apps[0].actions; impl EDT | none | uncovered |  |
| 33 | Action `setSunIntensity` (editor) | SCH apps[0].actions; impl EDT | none | uncovered |  |
| 34 | Action `undo` (editor) | SCH apps[0].actions; impl EDT | steps A5, A7, A31-A32 | pass | Undo button and mod+z; first undo ~24 s (latency) |
| 35 | Action `redo` (editor) | SCH apps[0].actions; impl EDT | steps A6, A33-A34 | pass | Redo and mod+shift+z |
| 36 | Action `commitCheckpoint` (editor) | SCH apps[0].actions; impl EDT | history H1-H2 | pass | Check In resets uncommitted count |
| 37 | Action `createAlternative` (editor) | SCH apps[0].actions; impl EDT | history H5-H6 | pass |  |
| 38 | Action `switchAlternative` (editor) | SCH apps[0].actions; impl EDT | history H7-H8 | pass |  |
| 39 | Action `checkoutCheckpoint` (editor) | SCH apps[0].actions; impl EDT | history H3-H4 | pass |  |
| 40 | Action `revertToCommand` (editor) | SCH apps[0].actions; impl EDT | none | uncovered | command-row revert in History |
| 41 | Action `historyEditBegin` (editor) | SCH apps[0].actions; impl EDT | none | uncovered | history edit flow |
| 42 | Action `historyEditInput` (editor) | SCH apps[0].actions; impl EDT | none | uncovered | history edit flow |
| 43 | Action `historyEditUseSelection` (editor) | SCH apps[0].actions; impl EDT | none | uncovered | history edit flow |
| 44 | Action `historyEditWithdraw` (editor) | SCH apps[0].actions; impl EDT | none | uncovered | history edit flow |
| 45 | Action `historyEditAccept` (editor) | SCH apps[0].actions; impl EDT | none | uncovered | history edit flow |
| 46 | Action `historyEditDiscard` (editor) | SCH apps[0].actions; impl EDT | none | uncovered | history edit flow |
| 47 | Action `historyEditRestore` (editor) | SCH apps[0].actions; impl EDT | none | uncovered | history edit flow |
| 48 | Action `historyEditFinalize` (editor) | SCH apps[0].actions; impl EDT | none | uncovered | history edit flow |
| 49 | Action `historyEditCommit` (editor) | SCH apps[0].actions; impl EDT | none | uncovered | history edit flow; destructive; dialog finalizeHistoryEdit |
| 50 | Action `historyEditBack` (editor) | SCH apps[0].actions; impl EDT | none | uncovered | history edit flow |
| 51 | Action `historyEditExit` (editor) | SCH apps[0].actions; impl EDT | none | uncovered | history edit flow |
| 52 | Action `historyEditCancelReplay` (editor) | SCH apps[0].actions; impl EDT | none | uncovered | history edit flow |
| 53 | Action `historyEditRerun` (editor) | SCH apps[0].actions; impl EDT | none | uncovered | history edit flow |
| 54 | Action `copy` (editor) | SCH apps[0].actions; impl EDT | history B2; viewer V11 | fail | no clipboard hooks in process editor, nothing pasted |
| 55 | Action `cut` (editor) | SCH apps[0].actions; impl EDT | history B3 | fail | no clipboard hooks; Paste restores nothing |
| 56 | Action `paste` (editor) | SCH apps[0].actions; impl EDT | history B2-B3 | fail | no step added |
| 57 | Action `setActiveUtility` (editor) | SCH apps[0].actions; impl EDT | place PL0, PL3 | pass | select and placeCapability arming observed; return to select not reached (PL5 fails) |
| 58 | Action `recordTutorial` (editor) | SCH apps[0].actions; impl EDT | none | uncovered |  |
| 59 | Action `setHistoryCommandFilter` (editor) | SCH apps[0].actions; impl EDT | none | uncovered | History panel filter |
| 60 | Action `noteShellCommand` (editor) | SCH apps[0].actions; impl EDT | none | uncovered | shell-side bookkeeping |
| 61 | Action `interactionSelect` (editor) | SCH apps[0].actions; impl EDT | history S1, S3-S4, S7-S8 | pass | row click and viewport pick |
| 62 | Action `interactionHover` (editor) | SCH apps[0].actions; impl EDT | none (precondition only in B1, failing) | uncovered |  |
| 63 | Action `clearSelection` (editor) | SCH apps[0].actions; impl EDT | history S2, S5 | pass |  |
| 64 | Action `selectAll` (editor) | SCH apps[0].actions; impl EDT | history B1 | fail | no selection: geometry domain is flat, topology empty |
| 65 | Action `setSelectionMode` (editor) | SCH apps[0].actions; impl EDT | history S10-S12 | pass | UI offers Single and Multiple; manifest declares only single |
| 66 | Action `setInteractionGranularity` (editor) | SCH apps[0].actions; impl EDT | history S6, S9 (face pick S7-S8) | pass | accepted; no observable difference recorded |
| 67 | Action `cancelTypedOperation` (editor) | SCH apps[0].actions; impl EDT | none (older cancel-load probe, no verdict) | uncovered |  |
| 68 | Action `hostEvent` (editor) | SCH apps[0].actions; impl EDT | none | uncovered | host-internal |
| 69 | Action `exportArtifactDocument` (editor) | SCH apps[0].actions; impl EDT | transfer X5-X6 | pass | Export Document, file saved |
| 70 | Action `importArtifactDocument` (editor) | SCH apps[0].actions; impl EDT | transfer X11-X12 | pass | Import Document restores Timber Beam |
| 71 | Action `copy` (viewer) | SCH apps[1].actions | viewer V10-V11 | fail | viewer Copy: UnsupportedOwner, reserved viewer route has no producer |
| 72 | Action `recordTutorial` (viewer) | SCH apps[1].actions | none | uncovered |  |
| 73 | Action `setHistoryCommandFilter` (viewer) | SCH apps[1].actions | none | uncovered |  |
| 74 | Action `noteShellCommand` (viewer) | SCH apps[1].actions | none | uncovered |  |
| 75 | Action `cancelTypedOperation` (viewer) | SCH apps[1].actions | none | uncovered |  |
| 76 | Action `hostEvent` (viewer) | SCH apps[1].actions | none | uncovered |  |
| 77 | Action `exportArtifactDocument` (viewer) | SCH apps[1].actions | viewer V12 | fail | viewer Export Document: no download, shell.documentTransfer.export-failed |
| 78 | Action `importArtifactDocument` (viewer) | SCH apps[1].actions | viewer V5 (declared only) | uncovered | declared in viewer Actions, never invoked |
| 79 | Command `setContributions` (host) | SCH apps[0].commands | panels P1-P4 (indirect) | pass | host command feeding extension machines; no direct assertion |
| 80 | Panel Artifact (editor) | SCH apps[0].panelTabs | steps A8, A11, A14 | pass | steps section and rows |
| 81 | Panel Catalogue | SCH apps[0].panelTabs; contributions.panels | panels P4, P10; place PL1 | pass | installed capabilities listed; removed one dropped |
| 82 | Panel Workshop | SCH apps[0].panelTabs | panels P1-P11 | pass | installed vs uninstalled sections, install, remove |
| 83 | Panel Inspection | SCH apps[0].panelTabs | steps A16-A22 | pass | field edits, move |
| 84 | Panel History (editor) | SCH apps[0].panelTabs | history H1-H8 | pass | uncommitted count, checkpoints, alternatives |
| 85 | Actions list (palette) | SCH apps[0].actions inPalette | steps A1; docs D0 | pass | lists editor actions |
| 86 | Viewer Artifact panel | SCH apps[1] (shared Artifact panel) | viewer V4 | pass | lists Process viewer as open-with |
| 87 | Viewer Actions panel | SCH apps[1].actions | viewer V5-V6 | pass | exactly Copy, Export Document, Import Document; read-only |
| 88 | Viewer History panel | SCH apps[1].panelTabs | none | uncovered |  |
| 89 | Editor/Viewer role switch | SCH apps[0].modes; apps[1] | viewer V2, V3, V7, V8 | pass | V13 fails after refused viewer turn |
| 90 | Navbar example picker | SCH manifest.examples; setActiveExample | docs D10-D21 | pass | Demo, Concrete Forest, No example |
| 91 | Keybinding mod+z (undo) | SCH apps[0].keybindings | steps A31-A32 | pass |  |
| 92 | Keybinding mod+shift+z (redo) | SCH apps[0].keybindings | steps A33-A34 | pass |  |
| 93 | Keybinding [ (stepCursorBack) | SCH apps[0].keybindings | steps K1-K2 | pass |  |
| 94 | Keybinding ] (stepCursorForward) | SCH apps[0].keybindings | steps K3-K4 | pass |  |
| 95 | Keybinding escape (engagementAbort) | SCH apps[0].keybindings | steps A35-A36 | pass | weak assertion |
| 96 | Keybinding delete (removeSelectedStep) | SCH apps[0].keybindings | steps A28-A30 | pass | viewport focused; A37-A38 (focus on tree row) observed as no-op, not asserted |
| 97 | Keybinding backspace (removeSelectedStep) | SCH apps[0].keybindings | none | uncovered |  |
| 98 | Keybinding mod+c (copy) | SCH apps[0].keybindings | history B2 | fail | see copy action |
| 99 | Keybinding mod+x (cut) | SCH apps[0].keybindings | history B3 | fail | see cut action |
| 100 | Keybinding mod+v (paste) | SCH apps[0].keybindings | history B2-B3 | fail | see paste action |
| 101 | Keybinding mod+a (selectAll) | SCH apps[0].keybindings | history B1 | fail | see selectAll action |
| 102 | Viewer keybinding mod+c (copy) | SCH apps[1].keybindings | viewer V11 | fail | see viewer copy |
| 103 | Utility select | SCH apps[0].utilities | place PL0, PL3 (default) | pass | default utility |
| 104 | Utility cut | SCH apps[0].utilities | none | uncovered |  |
| 105 | Utility drill | SCH apps[0].utilities | none | uncovered |  |
| 106 | Utility attach | SCH apps[0].utilities | none | uncovered |  |
| 107 | Domain geometry (flat hierarchy) | SCH apps[0].interactions geometry | history S1-S12 | pass | flat hierarchy; selectAll empty |
| 108 | Granularity object | SCH interactions geometry granularities | history S9 | pass | accepted only |
| 109 | Granularity face | SCH interactions geometry granularities | history S6-S8 | pass | face pick selects stock |
| 110 | Selection mode single | SCH interactions geometry selection.modes | history S10-S12 | pass | manifest declares only single; UI also offers Multiple |
| 111 | Selection method pick | SCH interactions geometry selection.methods | history S3-S4 | pass |  |
| 112 | Selection merge replace | SCH interactions geometry selection.merges | history S1 (implicit) | pass | implicit only |
| 113 | Hover channel pointer | SCH interactions geometry hover | none (precondition in B1, failing) | uncovered |  |
| 114 | Example demo | SCH manifest.examples | docs D11-D12, D19-D21; history H0; transfer X0 | pass |  |
| 115 | Example concrete-forest | SCH manifest.examples | docs D8-D9, D14-D15 | pass | older cancel-load probe has no verdict |
| 116 | Example drilled-plate (setActiveExample option) | SCH apps[0].actions setActiveExample args | docs D4-D5 | pass | not in manifest.examples |
| 117 | Example timber-beam-joinery (setActiveExample option) | SCH apps[0].actions setActiveExample args | docs D6-D7 | pass | not in manifest.examples |
| 118 | No example (empty default document) | navbar picker | docs D17-D18 | pass |  |
| 119 | Export format STEP | SCH artifactKinds exportStdioKinds stdio.step | transfer X1, X8 | pass |  |
| 120 | Export format OBJ | SCH artifactKinds exportStdioKinds stdio.obj | transfer X2 | pass |  |
| 121 | Export format STL | SCH artifactKinds exportStdioKinds stdio.stl | transfer X3 | pass |  |
| 122 | Export format GLB | SCH artifactKinds exportStdioKinds stdio.gltf | transfer X4 | pass |  |
| 123 | Import format STEP | SCH artifactKinds importStdioKinds stdio.step | transfer X15, Fgarbage-b | pass |  |
| 124 | Import format OBJ | SCH artifactKinds importStdioKinds stdio.obj | none | uncovered |  |
| 125 | Import format STL | SCH artifactKinds importStdioKinds stdio.stl | none | uncovered |  |
| 126 | Import from JSON and TXT counterparts | SCH contributions.ioEntries (s.stdio.json, s.stdio.txt) | none | uncovered |  |
| 127 | Stock kind box | SCH setStock args kind | docs D1; transfer X7 | pass |  |
| 128 | Stock kind cylinder | SCH setStock args kind | docs D1; transfer X10 | pass |  |
| 129 | Stock kind sphere | SCH setStock args kind | docs D1; transfer X16 | pass |  |
| 130 | Fault process3d.action.invalid | SCH apps[0].faultNotices | none | uncovered |  |
| 131 | Fault process3d.media.export | SCH apps[0].faultNotices | none | uncovered |  |
| 132 | Dialog finalizeHistoryEdit | SCH apps[0].dialogs | none | uncovered |  |
| 133 | Cancel replay banner (cancel load) | SCH apps[0] cancelTypedOperation; probe process-cancel-load.json | none (probe only, no verdict) | uncovered | older base-cancel-load run, no assertions |
| 134 | Machine Chop Saw (`chopSaw`: chop) | EXT/metal/🧩️component/🔣️.json | panels P3-P4 (Chop asserted) | pass | listed; capability exercised |
| 135 | Machine Angle Grinder (`angleGrinder`: grindCut) | EXT/metal/🧩️component/🔣️.json | listed only | uncovered | listed in Workshop (P1 for wood, P2 for metal/concrete/robotic); capability unused |
| 136 | Machine Pillar Drill (`pillarDrill`: bore) | EXT/metal/🧩️component/🔣️.json | listed only | uncovered | listed in Workshop (P1 for wood, P2 for metal/concrete/robotic); capability unused |
| 137 | Machine Mag Drill (`magDrill`: annularBore) | EXT/metal/🧩️component/🔣️.json | listed only | uncovered | listed in Workshop (P1 for wood, P2 for metal/concrete/robotic); capability unused |
| 138 | Machine Plasma Cutter (`plasmaCutter`: plasmaCut) | EXT/metal/🧩️component/🔣️.json | listed only | uncovered | listed in Workshop (P1 for wood, P2 for metal/concrete/robotic); capability unused |
| 139 | Machine MIG Welder (`migWelder`: weldBead, weldPlate) | EXT/metal/🧩️component/🔣️.json | listed only | uncovered | listed in Workshop (P1 for wood, P2 for metal/concrete/robotic); capability unused |
| 140 | Machine Stud Welder (`studWelder`: stud) | EXT/metal/🧩️component/🔣️.json | listed only | uncovered | listed in Workshop (P1 for wood, P2 for metal/concrete/robotic); capability unused |
| 141 | Machine Circular Saw (`circularSaw`: crosscut) | EXT/wood/🧩️component/🔣️.json | listed only | uncovered | listed in Workshop (P1 for wood, P2 for metal/concrete/robotic); capability unused |
| 142 | Machine Table Saw (`tableSaw`: rip) | EXT/wood/🧩️component/🔣️.json | listed only | uncovered | listed in Workshop (P1 for wood, P2 for metal/concrete/robotic); capability unused |
| 143 | Machine Band Saw (`bandSaw`: curveCut) | EXT/wood/🧩️component/🔣️.json | listed only | uncovered | listed in Workshop (P1 for wood, P2 for metal/concrete/robotic); capability unused |
| 144 | Machine Chain Saw (`chainSaw`: roughCut) | EXT/wood/🧩️component/🔣️.json | listed only | uncovered | listed in Workshop (P1 for wood, P2 for metal/concrete/robotic); capability unused |
| 145 | Machine Drill Press (`drillPress`: bore) | EXT/wood/🧩️component/🔣️.json | listed only | uncovered | listed in Workshop (P1 for wood, P2 for metal/concrete/robotic); capability unused |
| 146 | Machine CNC Router (`cncRouter`: pocket, bore) | EXT/wood/🧩️component/🔣️.json | listed only | uncovered | listed in Workshop (P1 for wood, P2 for metal/concrete/robotic); capability unused |
| 147 | Machine Doweling Jig (`dowelJig`: dowel) | EXT/wood/🧩️component/🔣️.json | listed only | uncovered | listed in Workshop (P1 for wood, P2 for metal/concrete/robotic); capability unused |
| 148 | Machine Screw Gun (`screwGun`: screw) | EXT/wood/🧩️component/🔣️.json | listed only | uncovered | listed in Workshop (P1 for wood, P2 for metal/concrete/robotic); capability unused |
| 149 | Machine Diamond Saw (`diamondSaw`: crosscut) | EXT/concrete/🧩️component/🔣️.json | panels P3-P4 (Crosscut asserted) | pass | listed; capability exercised |
| 150 | Machine Wall Saw (`wallSaw`: wallCut) | EXT/concrete/🧩️component/🔣️.json | listed only | uncovered | listed in Workshop (P1 for wood, P2 for metal/concrete/robotic); capability unused |
| 151 | Machine Wire Saw (`wireSaw`: wireCut) | EXT/concrete/🧩️component/🔣️.json | listed only | uncovered | listed in Workshop (P1 for wood, P2 for metal/concrete/robotic); capability unused |
| 152 | Machine Core Drill (`coreDrill`: core) | EXT/concrete/🧩️component/🔣️.json | listed only | uncovered | listed in Workshop (P1 for wood, P2 for metal/concrete/robotic); capability unused |
| 153 | Machine Rotary Hammer (`rotaryHammer`: anchorHole) | EXT/concrete/🧩️component/🔣️.json | listed only | uncovered | listed in Workshop (P1 for wood, P2 for metal/concrete/robotic); capability unused |
| 154 | Machine Anchor Setter (`anchorSetter`: anchor) | EXT/concrete/🧩️component/🔣️.json | listed only | uncovered | listed in Workshop (P1 for wood, P2 for metal/concrete/robotic); capability unused |
| 155 | Machine Surface Grinder (`surfaceGrinder`: grind) | EXT/concrete/🧩️component/🔣️.json | listed only | uncovered | listed in Workshop (P1 for wood, P2 for metal/concrete/robotic); capability unused |
| 156 | Machine 6-Axis Robotic Mill (`sixAxisMill`: mill, bore) | EXT/robotic/🧩️component/🔣️.json | listed only | uncovered | listed in Workshop (P1 for wood, P2 for metal/concrete/robotic); capability unused |
| 157 | Machine 5-Axis Gantry CNC (`gantryCnc`: mill, saw) | EXT/robotic/🧩️component/🔣️.json | listed only | uncovered | listed in Workshop (P1 for wood, P2 for metal/concrete/robotic); capability unused |
| 158 | Machine Waterjet (`waterjet`: jetCut) | EXT/robotic/🧩️component/🔣️.json | panels P3-P4, P6-P10 (Jet Cut asserted, removal) | pass | listed; capability exercised |
| 159 | Machine Laser Cutter (`laserCutter`: laserCut) | EXT/robotic/🧩️component/🔣️.json | listed only | uncovered | listed in Workshop (P1 for wood, P2 for metal/concrete/robotic); capability unused |
| 160 | Machine Robotic Assembler (`assembler`: place) | EXT/robotic/🧩️component/🔣️.json | listed only | uncovered | listed in Workshop (P1 for wood, P2 for metal/concrete/robotic); capability unused |
| 161 | Demo machine Generic Saw (cut) | SCH manifest.examples demo artifactJson | panels P1 (listed); place PL2 (cut placement) | fail | placement PL2 path fails (see placeCapability) |
| 162 | Demo machine Generic Drill | SCH manifest.examples demo artifactJson | panels P1 (listed) | uncovered | capability unused |
| 163 | Demo machine Generic Attacher | SCH manifest.examples demo artifactJson | panels P1 (listed) | uncovered | capability unused |
| 164 | Extension rules and parameters (max cut depth, reach) | EXT/*/🧩️component/🔣️.json contributions | none | uncovered | unit tests only |

Counts: total 164 (actions 79: editor 70, viewer 8, host command 1), pass 71, fail 15, uncovered 78.

## Uncovered features

- Action `setSnapshot` (editor) (Action)
- Action `updateWorkshopMachine` (editor) (Action)
- Action `dropStep` (editor) (Action)
- Action `worldPointerMove` (editor) (Action)
- Action `worldFaceDragEnd` (editor) (Action)
- Action `engagementSubmit` (editor) (Action)
- Action `engagementInput` (editor) (Action)
- Action `setCamera` (editor) (Action)
- Action `toggleSun` (editor) (Action)
- Action `setSunAzimuth` (editor) (Action)
- Action `setSunElevation` (editor) (Action)
- Action `setSunIntensity` (editor) (Action)
- Action `revertToCommand` (editor) (Action)
- Action `historyEditBegin` (editor) (Action)
- Action `historyEditInput` (editor) (Action)
- Action `historyEditUseSelection` (editor) (Action)
- Action `historyEditWithdraw` (editor) (Action)
- Action `historyEditAccept` (editor) (Action)
- Action `historyEditDiscard` (editor) (Action)
- Action `historyEditRestore` (editor) (Action)
- Action `historyEditFinalize` (editor) (Action)
- Action `historyEditCommit` (editor) (Action)
- Action `historyEditBack` (editor) (Action)
- Action `historyEditExit` (editor) (Action)
- Action `historyEditCancelReplay` (editor) (Action)
- Action `historyEditRerun` (editor) (Action)
- Action `recordTutorial` (editor) (Action)
- Action `setHistoryCommandFilter` (editor) (Action)
- Action `noteShellCommand` (editor) (Action)
- Action `interactionHover` (editor) (Action)
- Action `cancelTypedOperation` (editor) (Action)
- Action `hostEvent` (editor) (Action)
- Action `recordTutorial` (viewer) (Action)
- Action `setHistoryCommandFilter` (viewer) (Action)
- Action `noteShellCommand` (viewer) (Action)
- Action `cancelTypedOperation` (viewer) (Action)
- Action `hostEvent` (viewer) (Action)
- Action `importArtifactDocument` (viewer) (Action)
- Viewer History panel (Panel)
- Keybinding backspace (removeSelectedStep) (Keybinding)
- Utility cut (Utility)
- Utility drill (Utility)
- Utility attach (Utility)
- Hover channel pointer (Interaction)
- Import format OBJ (Example/format/stock/fault)
- Import format STL (Example/format/stock/fault)
- Import from JSON and TXT counterparts (Example/format/stock/fault)
- Fault process3d.action.invalid (Example/format/stock/fault)
- Fault process3d.media.export (Example/format/stock/fault)
- Dialog finalizeHistoryEdit (Example/format/stock/fault)
- Cancel replay banner (cancel load) (Example/format/stock/fault)
- Machine Angle Grinder (`angleGrinder`: grindCut) (Machine)
- Machine Pillar Drill (`pillarDrill`: bore) (Machine)
- Machine Mag Drill (`magDrill`: annularBore) (Machine)
- Machine Plasma Cutter (`plasmaCutter`: plasmaCut) (Machine)
- Machine MIG Welder (`migWelder`: weldBead, weldPlate) (Machine)
- Machine Stud Welder (`studWelder`: stud) (Machine)
- Machine Circular Saw (`circularSaw`: crosscut) (Machine)
- Machine Table Saw (`tableSaw`: rip) (Machine)
- Machine Band Saw (`bandSaw`: curveCut) (Machine)
- Machine Chain Saw (`chainSaw`: roughCut) (Machine)
- Machine Drill Press (`drillPress`: bore) (Machine)
- Machine CNC Router (`cncRouter`: pocket, bore) (Machine)
- Machine Doweling Jig (`dowelJig`: dowel) (Machine)
- Machine Screw Gun (`screwGun`: screw) (Machine)
- Machine Wall Saw (`wallSaw`: wallCut) (Machine)
- Machine Wire Saw (`wireSaw`: wireCut) (Machine)
- Machine Core Drill (`coreDrill`: core) (Machine)
- Machine Rotary Hammer (`rotaryHammer`: anchorHole) (Machine)
- Machine Anchor Setter (`anchorSetter`: anchor) (Machine)
- Machine Surface Grinder (`surfaceGrinder`: grind) (Machine)
- Machine 6-Axis Robotic Mill (`sixAxisMill`: mill, bore) (Machine)
- Machine 5-Axis Gantry CNC (`gantryCnc`: mill, saw) (Machine)
- Machine Laser Cutter (`laserCutter`: laserCut) (Machine)
- Machine Robotic Assembler (`assembler`: place) (Machine)
- Demo machine Generic Drill (Machine)
- Demo machine Generic Attacher (Machine)
- Extension rules and parameters (max cut depth, reach) (Machine)

## Known failures

- placeCapability (PL5): Armed placement panics in the guest (`ordered-map root must be explicitly retired`) in run p1-place (06:24, before the fix in `placement-panic.md`). The fix is cargo-tested only; the browser scenario has not been re-run. Status: fail, stale.
- loadModelRequest and importModelFile, oversized file (Foversized-b): no refusal notice. Rust file-picker Err branch in `🧰️framework/.../📂️doc-open/🎨️theme-file-import-and-accessibility/🦀️.rs` lines ~250-256 only logs and returns an empty list (treated as cancel). The TS path notifies `import-size-limit`. Also the demo STEP export (25,686 B) exceeds the 24,576 B limit, so an exported document cannot be re-imported via Load Model.
- viewer copy (V11), viewer Export Document (V12), role switch back (V13, V14): `UnsupportedOwner: registered reserved viewer route lacks its original producer` from the viewer trait default `build_reserved_tool_job` (`.../👁️artifact-viewer-trait/🦀️.rs:199-201`). The process viewer does not override it. Suspect a held refusal after a refused viewer turn.
- selectAll (B1): no selection. Geometry domain is `hierarchy: flat`, so topology is empty and SelectAll selects nothing (`.../🧭️interaction/🦀️.rs:112`, arm about line 387).
- copy, cut, paste (B2, B3, editor): the process editor implements none of `copy_fragment`, `paste_operations`, `cut_operations`, `clipboard_media_type`. Default None at `.../✏️artifact-editor-trait/🦀️.rs:351`.

## Observations (not counted as failures)

- Delete with focus on a tree row (A37-A38): no removal. `controlOwnsKeyboardEvent` (`…/⌨️keyboard-chords/🟦️.ts`, `closest('button,...')` clause) gives the row ownership. Intended widget ownership or a product defect is undecided. Not asserted.
- Set Selection Mode (S10): UI offers Single and Multiple, but the manifest declares only `single`. Clarify which is correct.
- Undo latency: first Undo after Add Step takes 23.9-25.4 s; main thread idle, the guest lane is held (shell warning from `handle-turn-drive/🟦️.ts:479`). Performance issue, not asserted.
- Undo of a step removal restores steps but not the cursor (cursor is on the config lane, outside history).
- Extension machines Chop Saw, Diamond Saw and Waterjet are the only capabilities exercised in a browser scenario; the other 24 machines are listed only.


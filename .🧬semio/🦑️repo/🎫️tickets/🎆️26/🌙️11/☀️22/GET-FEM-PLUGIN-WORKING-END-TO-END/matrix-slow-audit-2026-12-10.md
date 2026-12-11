# SLOW Row Audit of the v3 FEM Browser Matrix (2026-12-10)

Read-only audit. No source files were edited. The report, the parser and the builder are the only outputs of this audit.

## Scope and method

- Inputs: `🗑️generated/h1210e/{2d,3d,viewer2d,viewer3d}/results.jsonl` (416 rows in total: 2d 186, 3d 211, viewer2d 9, viewer3d 10). Budgets and judging: `matrix-v3/budgets.mjs`. Check definitions: `matrix-v3/checks-core.mjs`, `checks-model.mjs`, `checks-results.mjs`, `checks-viewer.mjs`. Harness: `matrix-v3/lib.mjs`, `matrix-v3/run.mjs`.
- SLOW means the check was correct but its first effect exceeded `interactiveMs`. The row's `effectMs` is the max of every `lat()`/`fx()`/`timed()` value the check recorded (run.mjs:91), unless the check returned its own `effectMs`. Ratio = effect / budget.
- Category is derived from the check id (the part after the app prefix), with the action text as fallback. Rule order: undo-redo, marquee, option toggle, selection pick, document edit, camera, window/panel, other. "Other" holds results and playback, the results Mode select, tree group expansion, and export.
- Parser and builder: `🗑️generated/audit/load.mjs` and `🗑️generated/audit/build-report.mjs` (run `node build-report.mjs` from that folder).
- Counts: 129 SLOW rows (2d 67, 3d 62); 8 SKIP rows, all in 3d; no FAIL, BOOT-HANG or settle SLOW rows. Median SLOW effect: 2d 1501 ms, 3d 1581 ms. The viewer apps have 0 SLOW rows.
- Caveat: the rows are not separated into guest and harness time. Where the harness is a suspect, section 3 says so and why. No trace was taken.

## 1. SLOW rows (129)

Sorted by app, then category, then effect (largest first). Ratio = effect / budget.

| # | app | id | category | effect ms | budget ms | ratio |
|---|---|---|---|---|---|---|
| 1 | 2d | act.addMemberUdl | document edit | 2557 | 1500 | 1.7 |
| 2 | 2d | act.addAreaLoad | document edit | 2252 | 1500 | 1.5 |
| 3 | 2d | act.addNodalLoad | document edit | 2086 | 1500 | 1.39 |
| 4 | 2d | act.scaleSelection | document edit | 1932 | 1500 | 1.29 |
| 5 | 2d | act.translateSelection | document edit | 1902 | 1500 | 1.27 |
| 6 | 2d | del.inspection-region | document edit | 1872 | 1500 | 1.25 |
| 7 | 2d | del.inspection-combination | document edit | 1818 | 1500 | 1.21 |
| 8 | 2d | del.key-tree | document edit | 1788 | 1500 | 1.19 |
| 9 | 2d | del.key-canvas | document edit | 1783 | 1500 | 1.19 |
| 10 | 2d | act.rotateSelection | document edit | 1721 | 1500 | 1.15 |
| 11 | 2d | del.backspace-canvas | document edit | 1711 | 1500 | 1.14 |
| 12 | 2d | edit.node-x | document edit | 1710 | 1500 | 1.14 |
| 13 | 2d | del.inspection-support | document edit | 1619 | 1500 | 1.08 |
| 14 | 2d | edit.section-i | document edit | 1504 | 1500 | 1 |
| 15 | 2d | gumball.scale-uniform | document edit | 703 | 300 | 2.34 |
| 16 | 2d | gumball.translate | document edit | 601 | 300 | 2 |
| 17 | 2d | gumball.scale-axis | document edit | 578 | 300 | 1.93 |
| 18 | 2d | gumball.rotate-small | document edit | 515 | 300 | 1.72 |
| 19 | 2d | gumball.rotate-large | document edit | 476 | 300 | 1.59 |
| 20 | 2d | sel.marquee-tiny | marquee | 2026 | 300 | 6.75 |
| 21 | 2d | sel.lasso | marquee | 1896 | 300 | 6.32 |
| 22 | 2d | sel.marquee | marquee | 1729 | 300 | 5.76 |
| 23 | 2d | sel.mode-subtractive | option toggle | 1944 | 300 | 6.48 |
| 24 | 2d | sel.mode-invertive | option toggle | 1805 | 300 | 6.02 |
| 25 | 2d | sel.mode-selective | option toggle | 1768 | 300 | 5.89 |
| 26 | 2d | sel.mode-additive | option toggle | 1765 | 300 | 5.88 |
| 27 | 2d | util.option-rotate | option toggle | 1681 | 300 | 5.6 |
| 28 | 2d | util.option-move | option toggle | 1312 | 300 | 4.37 |
| 29 | 2d | util.option-scale-axes | option toggle | 1210 | 300 | 4.03 |
| 30 | 2d | util.option-uniform-scale | option toggle | 968 | 300 | 3.23 |
| 31 | 2d | io.export | other | 22530 | 5000 | 4.51 |
| 32 | 2d | res.space-toggle | other | 2514 | 500 | 5.03 |
| 33 | 2d | res.mode-modal | other | 1954 | 1500 | 1.3 |
| 34 | 2d | res.mode-static | other | 1949 | 1500 | 1.3 |
| 35 | 2d | res.mode-return | other | 1837 | 1500 | 1.22 |
| 36 | 2d | res.source-live | other | 1505 | 1500 | 1 |
| 37 | 2d | res.mode-buckling | other | 1501 | 1500 | 1 |
| 38 | 2d | res.phase | other | 1347 | 500 | 2.69 |
| 39 | 2d | res.speed | other | 1125 | 500 | 2.25 |
| 40 | 2d | res.step-forward | other | 1006 | 500 | 2.01 |
| 41 | 2d | res.play-pause | other | 872 | 500 | 1.74 |
| 42 | 2d | res.step-back | other | 658 | 500 | 1.32 |
| 43 | 2d | tree.groups-expand | other | 445 | 300 | 1.48 |
| 44 | 2d | util.direct-click | selection pick | 2155 | 300 | 7.18 |
| 45 | 2d | sel.empty-click | selection pick | 2109 | 300 | 7.03 |
| 46 | 2d | sel.click-replace | selection pick | 1899 | 300 | 6.33 |
| 47 | 2d | sel.shift-ctrl-invertive | selection pick | 1664 | 300 | 5.55 |
| 48 | 2d | tree.select-loadCase | selection pick | 1500 | 300 | 5 |
| 49 | 2d | sel.shift-additive | selection pick | 1423 | 300 | 4.74 |
| 50 | 2d | tree.select-combination | selection pick | 1182 | 300 | 3.94 |
| 51 | 2d | sel.ctrl-subtractive | selection pick | 1171 | 300 | 3.9 |
| 52 | 2d | shell.inspection-panel | selection pick | 1064 | 300 | 3.55 |
| 53 | 2d | tree.select-loadNodal | selection pick | 1032 | 300 | 3.44 |
| 54 | 2d | tree.select-support | selection pick | 941 | 300 | 3.14 |
| 55 | 2d | tree.select-node | selection pick | 890 | 300 | 2.97 |
| 56 | 2d | tree.select-region | selection pick | 868 | 300 | 2.89 |
| 57 | 2d | tree.select-section | selection pick | 864 | 300 | 2.88 |
| 58 | 2d | tree.select-element | selection pick | 836 | 300 | 2.79 |
| 59 | 2d | tree.select-material | selection pick | 827 | 300 | 2.76 |
| 60 | 2d | util.hover-highlight | selection pick | 796 | 300 | 2.65 |
| 61 | 2d | hist.buttons | undo-redo | 1658 | 1500 | 1.11 |
| 62 | 2d | gumball.undo-step | undo-redo | 1084 | 300 | 3.61 |
| 63 | 2d | shell.settings-panel | window/panel | 615 | 300 | 2.05 |
| 64 | 2d | shell.command-menu | window/panel | 431 | 300 | 1.44 |
| 65 | 2d | shell.history-panel | window/panel | 410 | 300 | 1.37 |
| 66 | 2d | shell.results-panel | window/panel | 365 | 300 | 1.22 |
| 67 | 2d | shell.artifact-panel | window/panel | 349 | 300 | 1.16 |
| 68 | 3d | act.addNodalLoad | document edit | 2556 | 1500 | 1.7 |
| 69 | 3d | edit.material-g | document edit | 2464 | 1500 | 1.64 |
| 70 | 3d | act.addAreaLoad | document edit | 2411 | 1500 | 1.61 |
| 71 | 3d | del.backspace-canvas | document edit | 2088 | 1500 | 1.39 |
| 72 | 3d | act.addMemberUdl | document edit | 1983 | 1500 | 1.32 |
| 73 | 3d | del.key-tree | document edit | 1894 | 1500 | 1.26 |
| 74 | 3d | act.scaleSelection | document edit | 1889 | 1500 | 1.26 |
| 75 | 3d | del.inspection-element | document edit | 1879 | 1500 | 1.25 |
| 76 | 3d | act.translateSelection | document edit | 1781 | 1500 | 1.19 |
| 77 | 3d | del.backspace-tree | document edit | 1725 | 1500 | 1.15 |
| 78 | 3d | edit.load-member-wz | document edit | 1722 | 1500 | 1.15 |
| 79 | 3d | edit.section-j | document edit | 1717 | 1500 | 1.14 |
| 80 | 3d | edit.section-iy | document edit | 1696 | 1500 | 1.13 |
| 81 | 3d | del.inspection-solid | document edit | 1653 | 1500 | 1.1 |
| 82 | 3d | del.inspection-node | document edit | 1648 | 1500 | 1.1 |
| 83 | 3d | edit.node-x | document edit | 1583 | 1500 | 1.06 |
| 84 | 3d | act.rotateSelection | document edit | 1579 | 1500 | 1.05 |
| 85 | 3d | del.inspection-support | document edit | 1526 | 1500 | 1.02 |
| 86 | 3d | sel.marquee | marquee | 1320 | 300 | 4.4 |
| 87 | 3d | sel.marquee-tiny | marquee | 1250 | 300 | 4.17 |
| 88 | 3d | act.setSelectionMode | option toggle | 2687 | 1500 | 1.79 |
| 89 | 3d | theme.dark | option toggle | 1506 | 1500 | 1 |
| 90 | 3d | util.option-move | option toggle | 1026 | 300 | 3.42 |
| 91 | 3d | util.option-scale-axes | option toggle | 804 | 300 | 2.68 |
| 92 | 3d | util.option-rotate | option toggle | 784 | 300 | 2.61 |
| 93 | 3d | util.option-move-planes | option toggle | 704 | 300 | 2.35 |
| 94 | 3d | util.option-uniform-scale | option toggle | 676 | 300 | 2.25 |
| 95 | 3d | io.export | other | 23474 | 5000 | 4.69 |
| 96 | 3d | res.stability | other | 1913 | 1500 | 1.28 |
| 97 | 3d | res.play-pause | other | 1655 | 500 | 3.31 |
| 98 | 3d | res.mode-buckling | other | 1599 | 1500 | 1.07 |
| 99 | 3d | res.mode-modal | other | 1552 | 1500 | 1.03 |
| 100 | 3d | res.speed | other | 1350 | 500 | 2.7 |
| 101 | 3d | res.step-forward | other | 1320 | 500 | 2.64 |
| 102 | 3d | res.phase | other | 1067 | 500 | 2.13 |
| 103 | 3d | res.space-toggle | other | 1005 | 500 | 2.01 |
| 104 | 3d | res.readouts | other | 856 | 500 | 1.71 |
| 105 | 3d | res.step-back | other | 780 | 500 | 1.56 |
| 106 | 3d | tree.groups-expand | other | 733 | 300 | 2.44 |
| 107 | 3d | tree.select-loadCase | selection pick | 2227 | 300 | 7.42 |
| 108 | 3d | tree.select-combination | selection pick | 2194 | 300 | 7.31 |
| 109 | 3d | tree.select-support | selection pick | 2123 | 300 | 7.08 |
| 110 | 3d | tree.select-element | selection pick | 1902 | 300 | 6.34 |
| 111 | 3d | sel.click-replace | selection pick | 1819 | 300 | 6.06 |
| 112 | 3d | tree.select-node | selection pick | 1692 | 300 | 5.64 |
| 113 | 3d | tree.select-loadNodal | selection pick | 1601 | 300 | 5.34 |
| 114 | 3d | tree.select-solid | selection pick | 1599 | 300 | 5.33 |
| 115 | 3d | tree.select-material | selection pick | 1532 | 300 | 5.11 |
| 116 | 3d | shell.inspection-panel | selection pick | 1530 | 300 | 5.1 |
| 117 | 3d | sel.shift-ctrl-invertive | selection pick | 1431 | 300 | 4.77 |
| 118 | 3d | tree.select-section | selection pick | 1428 | 300 | 4.76 |
| 119 | 3d | sel.ctrl-subtractive | selection pick | 1282 | 300 | 4.27 |
| 120 | 3d | sel.shift-additive | selection pick | 1002 | 300 | 3.34 |
| 121 | 3d | sel.empty-click | selection pick | 957 | 300 | 3.19 |
| 122 | 3d | hist.buttons | undo-redo | 1687 | 1500 | 1.12 |
| 123 | 3d | role.viewer-editor | window/panel | 1888 | 1500 | 1.26 |
| 124 | 3d | shell.settings-panel | window/panel | 621 | 300 | 2.07 |
| 125 | 3d | win.close | window/panel | 604 | 500 | 1.21 |
| 126 | 3d | shell.history-panel | window/panel | 473 | 300 | 1.58 |
| 127 | 3d | shell.command-menu | window/panel | 408 | 300 | 1.36 |
| 128 | 3d | shell.results-panel | window/panel | 393 | 300 | 1.31 |
| 129 | 3d | shell.artifact-panel | window/panel | 378 | 300 | 1.26 |

## 2. Statistics per category and app

SLOW rows only, with the total number of rows in each category for context. Medians are of the effect ms of the SLOW rows.

| app | category | SLOW rows | all rows in category | median effect ms | min effect ms | max effect ms |
|---|---|---|---|---|---|---|
| 2d | document edit | 19 | 77 | 1721 | 476 | 2557 |
| 2d | marquee | 3 | 3 | 1896 | 1729 | 2026 |
| 2d | option toggle | 8 | 10 | 1723 | 968 | 1944 |
| 2d | other | 13 | 46 | 1501 | 445 | 22530 |
| 2d | selection pick | 17 | 17 | 1064 | 796 | 2155 |
| 2d | undo-redo | 2 | 7 | 1371 | 1084 | 1658 |
| 2d | window/panel | 5 | 18 | 410 | 349 | 615 |
| 3d | document edit | 18 | 91 | 1753 | 1526 | 2556 |
| 3d | marquee | 2 | 3 | 1285 | 1250 | 1320 |
| 3d | option toggle | 7 | 7 | 804 | 676 | 2687 |
| 3d | other | 12 | 53 | 1335 | 733 | 23474 |
| 3d | selection pick | 15 | 16 | 1599 | 957 | 2227 |
| 3d | undo-redo | 1 | 7 | 1687 | 1687 | 1687 |
| 3d | window/panel | 7 | 19 | 473 | 378 | 1888 |

## 3. Rows whose SLOW cause does not look like guest command latency

Two checks were applied. Computed rule A flags SLOW rows whose effect is at least twice the median of their SLOW peers (same app and category). The groups below come from reading the check and harness code.

### Rule A outliers (computed)

| id | app | category | effect ms | median of peers | budget ms |
|---|---|---|---|---|---|
| util.direct-click | 2d | selection pick | 2155 | 1048 | 300 |
| sel.empty-click | 2d | selection pick | 2109 | 1048 | 300 |
| io.export | 2d | other | 22530 | 1424 | 5000 |
| act.setSelectionMode | 3d | option toggle | 2687 | 794 | 1500 |
| io.export | 3d | other | 23474 | 1320 | 5000 |
| role.viewer-editor | 3d | window/panel | 1888 | 440.5 | 1500 |

### 3.1 Edit and undo rows graded at the 300 ms UI budget (budget looks wrong)

The gumball drags change the document (commands 5 to 23 for translate) and the undo step reverts it. The budget file reserves 300 ms for pure UI and 1500 ms for edits and history (`budgets.mjs` BUDGET_MS, `edits`/`history`). These rows use the `utilities` area, so they were graded at 300 ms. Every one of them is under 1500 ms, so with the edit budget they would be PASS. The 3D gumball rows pass at 300 ms with effects of 16 to 39 ms, so the 2D cost (476 to 1084 ms) is specific to 2D and is not only a grading artefact. Both the class and the 2D path need a look.

| id | app | effect ms | budget ms | ratio |
|---|---|---|---|---|
| gumball.rotate-large | 2d | 476 | 300 | 1.59 |
| gumball.rotate-small | 2d | 515 | 300 | 1.72 |
| gumball.scale-axis | 2d | 578 | 300 | 1.93 |
| gumball.scale-uniform | 2d | 703 | 300 | 2.34 |
| gumball.translate | 2d | 601 | 300 | 2 |
| gumball.undo-step | 2d | 1084 | 300 | 3.61 |

### 3.2 Export rows: effect about 4.5 times the 5000 ms budget (unlike command latency)

Both apps take 22 to 23 s before the download event (2d archive 1974 bytes, 3d archive 6094 bytes). `exportArchive` (checks-core.mjs:730) starts the clock before `runAction("exportDocument")`, so the figure is runAction time plus any guest work before the download starts. Serialising a document this small should take far less than a second. This is more likely a wait in the command path or in the download handoff than the export itself. It needs a trace before it is treated as a guest latency problem.

| id | app | effect ms | budget ms | ratio |
|---|---|---|---|---|
| io.export | 2d | 22530 | 5000 | 4.51 |
| io.export | 3d | 23474 | 5000 | 4.69 |

### 3.3 Role switch graded at 1500 ms (budget inconsistent with the UI class)

Switching Viewer to Editor only changes which panels and actions are shown. The budget for `roles` is 1500 ms, while similar UI-only panel and window changes are graded at 300 to 500 ms. The row is SLOW in 3d only (1888 ms); 2d passes the same check at 1475 ms. Either the 3D role switch is slow, or the 1500 ms grade is too loose for a UI-only change. The check also includes polls on the palette and inspector, so the harness contributes to the number.

| id | app | effect ms | budget ms | ratio |
|---|---|---|---|---|
| role.viewer-editor | 3d | 1888 | 1500 | 1.26 |

### 3.4 Selection family: effect measured through inspector-reading polls (harness suspect)

Every pick, marquee and tree-row select measures time until an accept predicate becomes true. That predicate calls `selection()` and `selIds()`, which call `insp()`, which calls `ensureInsp()` (lib.mjs:175). `ensureInsp` can click a side panel and wait up to 8 s (`inspOnly`, `settled`). It also reads the inspector innerText with a 4 s timeout on each poll. The measured number therefore includes the cost of the predicate itself and any panel switch it triggers. Nothing in these rows separates that cost from guest selection latency. The rows are not all the same kind: `tree.select-*` runs through `selectRow` (lib.mjs:268), which starts its clock after `expandGroup`, while `pickAt` starts its clock after the hover. Both use the same predicate. The pattern is uniform (0.8 to 2.2 s in 2d and 0.9 to 2.2 s in 3d, against a 300 ms budget), which fits a harness floor better than a guest cause. Validate with a trace before changing the guest.

| id | app | effect ms | budget ms | ratio |
|---|---|---|---|---|
| shell.inspection-panel | 2d | 1064 | 300 | 3.55 |
| util.direct-click | 2d | 2155 | 300 | 7.18 |
| util.hover-highlight | 2d | 796 | 300 | 2.65 |
| sel.click-replace | 2d | 1899 | 300 | 6.33 |
| sel.shift-additive | 2d | 1423 | 300 | 4.74 |
| sel.ctrl-subtractive | 2d | 1171 | 300 | 3.9 |
| sel.shift-ctrl-invertive | 2d | 1664 | 300 | 5.55 |
| sel.empty-click | 2d | 2109 | 300 | 7.03 |
| sel.marquee | 2d | 1729 | 300 | 5.76 |
| sel.marquee-tiny | 2d | 2026 | 300 | 6.75 |
| sel.lasso | 2d | 1896 | 300 | 6.32 |
| tree.select-node | 2d | 890 | 300 | 2.97 |
| tree.select-element | 2d | 836 | 300 | 2.79 |
| tree.select-region | 2d | 868 | 300 | 2.89 |
| tree.select-support | 2d | 941 | 300 | 3.14 |
| tree.select-loadCase | 2d | 1500 | 300 | 5 |
| tree.select-loadNodal | 2d | 1032 | 300 | 3.44 |
| tree.select-combination | 2d | 1182 | 300 | 3.94 |
| tree.select-material | 2d | 827 | 300 | 2.76 |
| tree.select-section | 2d | 864 | 300 | 2.88 |
| shell.inspection-panel | 3d | 1530 | 300 | 5.1 |
| sel.click-replace | 3d | 1819 | 300 | 6.06 |
| sel.shift-additive | 3d | 1002 | 300 | 3.34 |
| sel.ctrl-subtractive | 3d | 1282 | 300 | 4.27 |
| sel.shift-ctrl-invertive | 3d | 1431 | 300 | 4.77 |
| sel.empty-click | 3d | 957 | 300 | 3.19 |
| sel.marquee | 3d | 1320 | 300 | 4.4 |
| sel.marquee-tiny | 3d | 1250 | 300 | 4.17 |
| tree.select-node | 3d | 1692 | 300 | 5.64 |
| tree.select-element | 3d | 1902 | 300 | 6.34 |
| tree.select-solid | 3d | 1599 | 300 | 5.33 |
| tree.select-support | 3d | 2123 | 300 | 7.08 |
| tree.select-loadCase | 3d | 2227 | 300 | 7.42 |
| tree.select-loadNodal | 3d | 1601 | 300 | 5.34 |
| tree.select-combination | 3d | 2194 | 300 | 7.31 |
| tree.select-material | 3d | 1532 | 300 | 5.11 |
| tree.select-section | 3d | 1428 | 300 | 4.76 |

### 3.5 Screenshot polling inside the measured window (harness suspect)

`hash()` takes a screenshot on every call (lib.mjs:432). `changed()` polls `hash()` every 30 ms (lib.mjs:434), and the hover check calls `hash()` twice per poll (checks-core.mjs:245). Each poll therefore costs one or more screenshot round trips, and the screenshot cost is likely a large part of `2d.util.hover-highlight` (796 ms) and `res.play-pause`. This was read from the code, not measured. `res.space-toggle` uses `settlePlayback`, which I did not read in full, so its cause is not established here.

| id | app | effect ms | budget ms | ratio |
|---|---|---|---|---|
| res.play-pause | 2d | 872 | 500 | 1.74 |
| util.hover-highlight | 2d | 796 | 300 | 2.65 |
| res.play-pause | 3d | 1655 | 500 | 3.31 |

### 3.6 Timer started before a Playwright action (harness contributes)

`openPanel` and `x.timed` (lib.mjs:44) start the clock before `click()`. Playwright's actionability wait (scroll, stability, hit-test) is therefore inside the number. The panel rows are 350 to 620 ms in both apps against a 300 ms budget. The click overhead may account for a share of that, but it was not measured. `theme.dark` (1506 ms against 1500) and `res.source-live` (1505 ms against 1500) are within 6 ms of their budget. Treat them as borderline, not as a regression.

| id | app | effect ms | budget ms | ratio |
|---|---|---|---|---|
| shell.artifact-panel | 2d | 349 | 300 | 1.16 |
| shell.history-panel | 2d | 410 | 300 | 1.37 |
| shell.results-panel | 2d | 365 | 300 | 1.22 |
| shell.settings-panel | 2d | 615 | 300 | 2.05 |
| shell.artifact-panel | 3d | 378 | 300 | 1.26 |
| shell.history-panel | 3d | 473 | 300 | 1.58 |
| shell.results-panel | 3d | 393 | 300 | 1.31 |
| shell.settings-panel | 3d | 621 | 300 | 2.07 |
| theme.dark | 3d | 1506 | 1500 | 1 |
| win.close | 3d | 604 | 500 | 1.21 |

### 3.7 Exact 1500 ms value

The measured effect is exactly 1500 ms, which equals the edit budget and is a round number. `selectRow` returns `Date.now() - t0` on success, and a timeout returns -1, so this is not a timeout value. It is probably a polling coincidence, but the cause was not identified. Re-measure before trusting it.

| id | app | effect ms | budget ms | ratio |
|---|---|---|---|---|
| tree.select-loadCase | 2d | 1500 | 300 | 5 |
| tree.select-loadCase | 3d | 2227 | 300 | 7.42 |

`3d.act.setSelectionMode` (2687 ms, two clicks, Single then Multiple) is the only Rule A flag outside the selection and export families; it is not analysed further here.

Rows in section 3 are listed for review and are not verdicts. The budget groups (3.1, 3.3) are a grading question for the matrix owner. The harness groups (3.4 to 3.7) need a trace before any guest change is made.

## 4. SKIP rows in 3D (all 8)

| id | area | action | skip reason (observed) | hides an untested feature? |
|---|---|---|---|---|
| sel.lasso | selection | Lasso Select polygon | no Lasso Select button | No Lasso control in the 3D editor source (rg for "lasso" finds it only in the 2D editor). The 2D lasso passes correctness and is SLOW only on latency (`2d.sel.lasso`, 1896 ms). Either 3D lasso is intentionally absent and the matrix should not expect it, or it is a missing feature. The skip hides nothing that exists, but the expectation in the matrix is wrong for 3D. |
| util.pan | utilities | Pan utility, slow drag +150,+100 | no Pan utility | No Pan utility in the 3D editor source. The camera pan itself is covered by `3d.cam.pan-right` and `3d.cam.pan-shift-middle` (both PASS). The utility-level pan is absent, so the skip hides nothing that exists. Like lasso, the matrix expects a control 3D does not have. |
| cam.set-camera | camera | Action Set Camera | host gesture only; covered by cam.orbit-middle, cam.pan-*, util.wheel-zoom | Host gesture, no fem3d control. Covered by `cam.orbit-middle`, `cam.pan-*` and `util.wheel-zoom`. Nothing hidden: the invariant (E3D-123) is exercised through those gestures. |
| focus.entity | inspection | Inspection Focus on node | selection highlight of node not measurable; view centre (400,500) tolerance 96 px; before Focus entity at (528,701), 238 px away; image changed after 602 ms; after Focus highlight not detectable | Focus exists in 3D: the source has a `focusEntity` action (manifest.rs:184) and a Rust unit test (commands/focus-entity). The browser matrix cannot see the result. The harness reports `image changed` (587 to 759 ms) but cannot locate the selection highlight in 3D, so the 'recentres within 12 percent of view' assertion never runs. The 2D equivalents (`2d.focus.*`) all PASS. This skip hides a real feature from the browser matrix: 3D Focus recentring is untested end to end. |
| focus.element | inspection | Inspection Focus on element | selection highlight of element not measurable; view centre (400,500) tolerance 96 px; before Focus entity at (385,646), 147 px away; image changed after 587 ms; after Focus highlight not detectable | Focus exists in 3D: the source has a `focusEntity` action (manifest.rs:184) and a Rust unit test (commands/focus-entity). The browser matrix cannot see the result. The harness reports `image changed` (587 to 759 ms) but cannot locate the selection highlight in 3D, so the 'recentres within 12 percent of view' assertion never runs. The 2D equivalents (`2d.focus.*`) all PASS. This skip hides a real feature from the browser matrix: 3D Focus recentring is untested end to end. |
| focus.solid | inspection | Inspection Focus on solid | selection highlight of solid not measurable; view centre (400,500) tolerance 96 px; before Focus entity at (549,734), 277 px away; image changed after 703 ms; after Focus highlight not detectable | Focus exists in 3D: the source has a `focusEntity` action (manifest.rs:184) and a Rust unit test (commands/focus-entity). The browser matrix cannot see the result. The harness reports `image changed` (587 to 759 ms) but cannot locate the selection highlight in 3D, so the 'recentres within 12 percent of view' assertion never runs. The 2D equivalents (`2d.focus.*`) all PASS. This skip hides a real feature from the browser matrix: 3D Focus recentring is untested end to end. |
| focus.support | inspection | Inspection Focus on support | selection highlight of support not measurable; view centre (400,500) tolerance 96 px; before Focus entity at (471,757), 267 px away; image changed after 759 ms; after Focus highlight not detectable | Focus exists in 3D: the source has a `focusEntity` action (manifest.rs:184) and a Rust unit test (commands/focus-entity). The browser matrix cannot see the result. The harness reports `image changed` (587 to 759 ms) but cannot locate the selection highlight in 3D, so the 'recentres within 12 percent of view' assertion never runs. The 2D equivalents (`2d.focus.*`) all PASS. This skip hides a real feature from the browser matrix: 3D Focus recentring is untested end to end. |
| focus.load | inspection | Inspection Focus on nodal load | selection highlight of loadNodal not measurable; view centre (400,500) tolerance 96 px; before Focus entity highlight off-screen or undetectable; image changed after 723 ms; after Focus highlight not detectable | Focus exists in 3D: the source has a `focusEntity` action (manifest.rs:184) and a Rust unit test (commands/focus-entity). The browser matrix cannot see the result. The harness reports `image changed` (587 to 759 ms) but cannot locate the selection highlight in 3D, so the 'recentres within 12 percent of view' assertion never runs. The 2D equivalents (`2d.focus.*`) all PASS. This skip hides a real feature from the browser matrix: 3D Focus recentring is untested end to end. |

Summary: 5 of 8 skips are Focus rows (`3d.focus.*`). They hide a feature that exists in 3D and whose result the browser matrix cannot check. The other 3 expect controls the 3D editor does not have (lasso, pan) or are host gestures that are covered elsewhere. The lasso and pan expectations look wrong for 3D and should be settled by the matrix owner.

# FEM Editor Browser Matrix: Failure Triage (run full-1205d)

Date: 2026-12-06. Read-only audit: no source file was edited, and the matrix was not re-run.
Inputs: `🗑️generated/full-1205d/{2d,3d}/results.jsonl`, `{2d,3d}.log`, `{2d,3d}/shots/*.png`, and the check code in `matrix-v3/` (`run.mjs`, `lib.mjs`, `checks-core.mjs`, `checks-model.mjs`, `checks-results.mjs`).
Replay tooling: `triage-scripts/classify-fails.mjs` (re-derives the reload policy from `run.mjs` and assigns each FAIL a class from the stall/refusal evidence in its own window and earlier checks of the same page session).

## Summary

- 2D: 128 PASS, 52 FAIL, 0 SKIP (180 rows including boot). 3D: 139 PASS, 62 FAIL, 3 SKIP (204 rows including boot).
- Classes (see tables below): 2D A 50 (own stall 22, same-session prior stall 27, dependent on io.export 1), C 2. 3D A 59 (own stall 42, prior stall 14, and 3 rows that are both A-own and B? or C?), B? 3. Totals: 109 A, 2 C, 3 B?.
- Almost every FAIL is a cascade from command-lane stalls (`plugin.command-stalled`). The stall is a product defect (B), and the matrix turns it into dozens of FAILs.
- Stall-flagged rows: 2D 22, 3D 44. The hard form "stayed pending for 16384 turns" appears in 4 rows in 2D (first at `2d.res.loop`) and 82 rows in 3D (first at `3d.ckp.commit`).
- The matrix does not reset the page after a stall. `run.mjs:69` reloads only when a check is `fresh` or when the previous check timed out with `timeout after`. `healthy()` (`lib.mjs:108-112`) checks only the "Loading plugins" text and the view element, so it stays true while the "has not answered" banner is shown. One stall therefore poisons the rest of its block: the 2D edit block (31 rows, `edit.node-x` to `edit.combination-add-term`) and the 3D edit block (43 rows).
- Downstream stalls are not flagged. `stallBand()` (`lib.mjs:40`) matches ASCII quotes, while the banner in the screenshots uses typographic quotes. For example `2d.edit.node-y` has `stall=false` although its screenshot shows "has not answered patchNode for 185 s". Verify this with a page-text probe before relying on it.
- The premise "after a stall every command is refused" is only partly right. Some later commands succeed in the same session without a reload (for example `2d.io.import-probe-json`, `3d.clip.cut-paste`, `3d.role.viewer-editor`). The stall is per command and the banner says "later input waits for it", so it blocks the lane for the duration of the stall, not permanently. Refusal messages appear only for inputs that arrive while a command is still pending.
- Independent (B/C) items, most important first, are in the last section. The main ones: the command-lane stall itself (B), three 3D Transform toggles that do not change the gizmo image (B?), the 3D copy/export path (B?), the harness reload and banner-detection gaps (C), and the `ctrl-subtractive` precondition (C).

## How the classes were assigned

- **A-own**: the check's own console window contains a stall or refusal (`[STALL: ...]` in the observed text), or the observed text carries a stall message.
- **A-prior**: no stall in the check's own window, but an earlier stall occurred in the same page session and no reload happened since. Reloads happen only at the points listed in the policy above; the replay script applies that policy (including the `after` hooks that set `needsReload` in `util.pan` (`checks-core.mjs:324`) and 2D `util.wheel-zoom` (`checks-core.mjs:329`)).
- **A-dep**: depends on an earlier check's result (`io.import-archive` needs `x.exported` from `io.export`, `checks-core.mjs:633-634`).
- **B?**: no stall in the session and the failure is a product-visible symptom, but the cause is not yet confirmed. Needs a probe.
- **C**: harness defect (wrong precondition, flaky detection, wrong reporting), with the cited line.

A-prior and A-dep are inferred from the replay and are not verified until a fresh-session rerun. Screenshots confirm the stall banners on the A-own cases examined (see "Screenshot evidence").

## Root stall events (first in-window stalls, product side, B)

| Check (dimension) | Operation held or refused | Evidence |
|---|---|---|
| `2d.sel.shift-additive` | `canvasPointerDown`, held 5000 ms, then the check times out at 120 s | results row, stall flag |
| `3d.sel.marquee` | `interactionSelect`; banner "has not answered Select for 35 s" | `3d.sel.marquee.png` |
| `2d.gumball.scale-uniform` | `canvasPointerMove`, then `canvasPointerUp` banner "for 223 s" | `2d.gumball.scale-uniform.png` |
| `2d.edit.node-x` | `patchNode`, banner "for 185 s"; the X read times out at 30 s | `2d.edit.node-y.png` |
| `3d.edit.node-y` | `patchNode` (locator timeout at 30 s) | results row |
| `3d.edit.load-nodal-value` | `patchLoad` held | results row |
| `2d.res.loop`, `3d.res.loop` | `setResultAnimation` held; the combobox readback does not change | results rows |
| `2d.edit.material-name` (cascade) | `noteShellCommand`, banner "for 157 s" | `2d.edit.material-name.png` |
| `3d.hist.palette-undo-redo`, `3d.ckp.commit`, `3d.ckp.checkout` | `noteShellCommand`; hard "stayed pending for 16384 turns" from `ckp.commit` onward | results rows |

## Screenshot evidence (representative)

- `2d/shots/2d.edit.node-y.png`: the Inspection panel shows the Node ridge with X=4 and Y=7.6, so the field exists. The banner says the app "has not answered patchNode for 185 s, later input waits for it". The edit was never applied, which is a stall symptom, not a missing field.
- `2d/shots/2d.edit.material-name.png`: MATERIALS (3) is collapsed and the banner reports `noteShellCommand` for 157 s. The "no tree row / Material$/" failure is caused by the frozen UI, which ignores the group-header click (`lib.mjs:214-222`).
- `2d/shots/2d.gumball.scale-uniform.png`: two nodes are selected, Uniform Scale is checked, and the banner reports `canvasPointerUp` for 223 s.
- `2d/shots/2d.gumball.rotate-small.png`: the rotate ring and handles are drawn with two nodes selected, and no banner is shown. The "no gumball handle found" failure is therefore a detection problem (C), not a missing gizmo.
- `3d/shots/3d.util.option-rotate.png`: the final state after the check. The gizmo with the Rotate ring is shown with all five options checked. The screenshot does not show the unchecked state, so B? needs a probe.
- `3d/shots/3d.sel.marquee.png`: banner "fem3d has not answered Select for 35 s, later input waits for it", selection summary still shown.
- `3d/shots/3d.act.setActiveExample.png` and `2d/shots/2d.io.export.png`: the Model viewport is blank while the tree is populated. In the 2D shot no banner is visible, so this may be a rendering problem after recovery (B?) or a capture timing artefact. Open question.

## Per-FAIL classification, 2D (52)

Columns: run order (boot excluded), check id, class, session segment from the replay, note, observed text (first 120 chars).

| n | check | class | seg | note | observed |
|---|---|---|---|---|---|
| 18 | sel.shift-additive | A-own | seg1 | stall or refusal inside the check window | timeout after 120 s [STALL: [os-shell] command stalled: fem canvasPointerDown has held fem#1's lane for 5000 ms (operati |
| 19 | sel.ctrl-subtractive | C | seg2 | precondition: needs the 2-entity selection left by sel.shift-additive; the reload after its timeout cleared it (checks-core.mjs:258) | before=[] after=[p0_l2] (-1 ms); expected fewer entities, A kept |
| 20 | sel.shift-ctrl-invertive | A-own | seg2 | stall or refusal inside the check window | base=[ridge] first=[ridge,p0_l2] second=[ridge,p0_l2] [STALL: [os-shell] command stalled: fem canvasPointerUp has held f |
| 21 | sel.empty-click | A-own | seg2 | stall or refusal inside the check window | summary=false [STALL: [os-shell] command stalled: fem canvasPointerDown has held fem#1's lane for 5000 ms (operation: ca |
| 22 | sel.mode-selective | A-prior | seg2 | same page session as an earlier stall (sel.shift-ctrl-invertive); no reload since | timeout after 120 s |
| 25 | sel.mode-invertive | A-own | seg3 | stall or refusal inside the check window | toggle on=1 off=1 [STALL: [os-shell] command stalled: fem hostEvent has held fem#1's lane for 5000 ms (operation: hostEv |
| 26 | sel.marquee | A-prior | seg3 | same page session as an earlier stall (sel.mode-invertive); no reload since | timeout after 120 s |
| 29 | util.pan | A-own | seg4 | stall or refusal inside the check window | view changed after -1 ms [STALL: [os-shell] command stalled: fem canvasPointerUp has held fem#1's lane for 5000 ms (oper |
| 34 | util.option-scale-axes | A-own | seg6 | in-window canvasPointerUp stall during the option toggle (checks-core.mjs:373-391) | unchecked=true gumball pixels 1583 -> 1583 rechecked=true -> 1584 [STALL: [os-shell] command stalled: fem canvasPointerU |
| 35 | util.option-uniform-scale | A-own | seg6 | in-window canvasPointerUp stall during the option toggle (checks-core.mjs:373-391) | unchecked=true gumball pixels 1583 -> 1535 rechecked=true -> 1861 [STALL: [os-shell] command stalled: fem canvasPointerU |
| 39 | gumball.rotate-small | C | seg8 | fresh session, rotate ring visible in 2d.gumball.rotate-small.png, on/off image diff empty within 15 s; same path passes in gumball.rotate-large (lib.mjs:384-396, checks-core.mjs:459) | no gumball handle found for Rotate (diff of image with option on/off empty) |
| 42 | gumball.scale-uniform | A-own | seg11 | in-window canvasPointerMove stall; 0 nodes moved; centroidShift=Infinity is an empty-array artefact (checks-core.mjs:448,451); history 5->0 | handle@596,806 commands 5->0 imageChanged=true fatal=0  moved 0 nodes [] centroidShift=Infinity uniform factor Infinity. |
| 65 | del.combination-term-zero | A-own | seg27 | stall or refusal inside the check window | inputs 3 -> 3, term removed after -1 ms [STALL: [os-shell] command stalled: fem patchCombination has held fem#1's lane f |
| 68 | ckp.switch-alternative | A-own | seg27 | stall or refusal inside the check window | alternatives [] [STALL: [os-shell] command stalled: fem noteShellCommand has held fem#1's lane for 5000 ms (operation: n |
| 69 | ckp.checkout | A-own | seg27 | stall or refusal inside the check window | timeout after 120 s [STALL: [os-shell] command stalled: fem noteShellCommand has held fem#1's lane for 5000 ms (operatio |
| 71 | edit.node-x | A-own | seg28 | stall or refusal inside the check window | locator.textContent: Timeout 30000ms exceeded. // [2m  - waiting for locator('[id="framework.panelTab.framework.panel.i |
| 72 | edit.node-y | A-prior | seg28 | same page session as an earlier stall (edit.node-x); no reload since | "Y" "7.6" -> "7.6" (wanted "2.5") in -1 ms |
| 73 | edit.element-kind | A-prior | seg28 | same page session as an earlier stall (edit.node-x); no reload since | field Kind missing |
| 74 | edit.element-start | A-prior | seg28 | same page session as an earlier stall (edit.node-x); no reload since | row /^e5\b/ not selectable |
| 75 | edit.element-end | A-own | seg28 | stall or refusal inside the check window | row /^e5\b/ not selectable [STALL: [os-shell] command stalled: fem noteShellCommand has held fem#1's lane for 5000 ms (o |
| 76 | edit.element-material | A-prior | seg28 | same page session as an earlier stall (edit.node-x); no reload since | field Material missing |
| 77 | edit.element-section | A-prior | seg28 | same page session as an earlier stall (edit.node-x); no reload since | field Section missing |
| 78 | edit.material-name | A-prior | seg28 | same page session as an earlier stall (edit.node-x); no reload since | no tree row / Material$/ |
| 79 | edit.material-e | A-prior | seg28 | same page session as an earlier stall (edit.node-x); no reload since | no tree row / Material$/ |
| 80 | edit.material-nu | A-prior | seg28 | same page session as an earlier stall (edit.node-x); no reload since | no tree row / Material$/ |
| 81 | edit.material-rho | A-prior | seg28 | same page session as an earlier stall (edit.node-x); no reload since | no tree row / Material$/ |
| 82 | edit.section-name | A-prior | seg28 | same page session as an earlier stall (edit.node-x); no reload since | no tree row / Section$/ |
| 83 | edit.section-area | A-own | seg28 | stall or refusal inside the check window | no tree row / Section$/ [STALL: [os-shell] command stalled: fem noteShellCommand has held fem#1's lane for 5000 ms (oper |
| 84 | edit.section-i | A-prior | seg28 | same page session as an earlier stall (edit.node-x); no reload since | no tree row / Section$/ |
| 85 | edit.support-node | A-prior | seg28 | same page session as an earlier stall (edit.node-x); no reload since | field Node missing |
| 86 | edit.support-tx | A-prior | seg28 | same page session as an earlier stall (edit.node-x); no reload since | field Tx missing |
| 87 | edit.support-ty | A-prior | seg28 | same page session as an earlier stall (edit.node-x); no reload since | field Ty missing |
| 88 | edit.support-rz | A-prior | seg28 | same page session as an earlier stall (edit.node-x); no reload since | field Rz missing |
| 89 | edit.region-name | A-own | seg28 | stall or refusal inside the check window | row /^r1\b/ not selectable [STALL: [os-shell] command stalled: fem noteShellCommand has held fem#1's lane for 5000 ms (o |
| 90 | edit.region-thickness | A-prior | seg28 | same page session as an earlier stall (edit.node-x); no reload since | row /^r1\b/ not selectable |
| 91 | edit.region-mesh | A-prior | seg28 | same page session as an earlier stall (edit.node-x); no reload since | row /^r1\b/ not selectable |
| 92 | edit.region-material | A-prior | seg28 | same page session as an earlier stall (edit.node-x); no reload since | field Material missing |
| 93 | edit.load-nodal-value | A-prior | seg28 | same page session as an earlier stall (edit.node-x); no reload since | row /^Ty .* @ p8_l1/ not selectable |
| 94 | edit.load-area-pressure | A-own | seg28 | stall or refusal inside the check window | row /^800 Pa @ r1/ not selectable [STALL: [os-shell] command stalled: fem noteShellCommand has held fem#1's lane for 500 |
| 95 | edit.load-member-wx | A-prior | seg28 | same page session as an earlier stall (edit.node-x); no reload since | precondition: member load row never appeared after addMemberUdl (; via command; args=[caseId,wy,wx,elementId]; execute 4 |
| 96 | edit.load-member-wy | A-prior | seg28 | same page session as an earlier stall (edit.node-x); no reload since | precondition: member load row never appeared after addMemberUdl (; via command; args=[caseId,wy,wx,elementId]; execute 7 |
| 97 | edit.loadcase-name | A-prior | seg28 | same page session as an earlier stall (edit.node-x); no reload since | row /^Dead Load\b/ not selectable |
| 98 | edit.loadcase-selfweight | A-own | seg28 | stall or refusal inside the check window | row /^Dead Load\b/ not selectable [STALL: [os-shell] command stalled: fem noteShellCommand has held fem#1's lane for 500 |
| 99 | edit.combination-name | A-prior | seg28 | same page session as an earlier stall (edit.node-x); no reload since | row /^ULS\b/ not selectable |
| 100 | edit.combination-term | A-prior | seg28 | same page session as an earlier stall (edit.node-x); no reload since | row /^ULS\b/ not selectable |
| 101 | edit.combination-add-term | A-prior | seg28 | same page session as an earlier stall (edit.node-x); no reload since | no Add Term control |
| 158 | res.loop | A-own | seg34 | stall or refusal inside the check window | Loop:Loop / Ping-Pong:Loop [STALL: [os-shell] command stalled: fem setResultAnimation has held fem#1's lane for 5000 ms  |
| 159 | res.waveform | A-own | seg34 | stall or refusal inside the check window | Ramp:Ramp / Sine:Ramp [STALL: input #16 setResultAnimation refused: dispatch-failed (user window=fem2d-results) — origin |
| 160 | res.phase | A-own | seg34 | stall or refusal inside the check window | phase 0.38 -> 0.5 imageChanged after -1 ms [STALL: input #17 setResultAnimation refused: dispatch-failed (user window=fe |
| 162 | res.resolve-after-edit | A-own | seg34 | stall or refusal inside the check window | row /^ridge\b/ not selectable; pending seen after -1 ms; solved after 3 ms; caption="Converged · 23 / 512 · Residual 5.6 |
| 163 | io.export | A-own | seg34 | stall or refusal inside the check window | no download event [STALL: input #38 noteShellCommand refused: dispatch-failed (user window=fem2d-results) — original-tur |
| 165 | io.import-archive | A-dep | seg34 | no archive because io.export failed (checks-core.mjs:633-634) | no exported archive (io.export failed or not run) |

## Per-FAIL classification, 3D (62)

| n | check | class | seg | note | observed |
|---|---|---|---|---|---|
| 21 | sel.marquee | A-own / C? | seg0 | in-window interactionSelect stall; Shift+drag as the 3D marquee gesture is an assumption (checks-core.mjs:283-291) | Shift+left drag (3D marquee is a host gesture, no Utilities entry): selection={"summary":true,"n":0,"id":null,"text":"SU |
| 22 | sel.marquee-tiny | A-prior | seg0 | same page session as an earlier stall (sel.marquee); no reload since | Shift+2 px drag selected=[] (-1 ms) |
| 35 | util.option-rotate | B? | seg2 | fresh session, no stall; Move and Move Planes toggles change the gizmo image, Rotate toggle-off does not; a 2-node Rotate toggle did change it in 3d.gumball.rotate-small (checks-core.mjs:373-391) | unchecked=true imageChanged=false rechecked=true imageRestored=true |
| 36 | util.option-scale-axes | B? | seg2 | fresh session, no stall; same as util.option-rotate (checks-core.mjs:373-391) | unchecked=true imageChanged=false rechecked=true imageRestored=true |
| 37 | util.option-uniform-scale | B? | seg2 | fresh session, no stall; same as util.option-rotate (checks-core.mjs:373-391) | unchecked=true imageChanged=false rechecked=true imageRestored=true |
| 53 | hist.palette-undo-redo | A-own | seg10 | stall or refusal inside the check window | timeout after 120 s [STALL: [os-shell] command stalled: fem noteShellCommand has held fem#1's lane for 5000 ms (operatio |
| 68 | ckp.commit | A-own | seg24 | stall or refusal inside the check window | ; via history; args=[]; execute 1503 ms; console errors 0; commands 4->4; pageTextChanged=true / CONSOLE FATAL: [os-shel |
| 69 | ckp.create-alternative | A-own | seg24 | stall or refusal inside the check window | ; via history; args=[]; execute 1504 ms; console errors 0; 'no checkpoint for alternative' errors=0 / CONSOLE FATAL: [os |
| 70 | ckp.switch-alternative | A-own | seg24 | stall or refusal inside the check window | alternatives [] [STALL: input #40 commitCheckpoint refused: dispatch-failed (user window=fem3d-model) — original-turn.na |
| 71 | ckp.checkout | A-own | seg24 | stall or refusal inside the check window | timeout after 120 s [STALL: input #42 noteShellCommand refused: dispatch-failed (user window=fem3d-model) — original-tur |
| 74 | edit.node-y | A-own | seg25 | stall or refusal inside the check window | locator.textContent: Timeout 30000ms exceeded. // [2m  - waiting for locator('[id="framework.panelTab.framework.panel.i |
| 75 | edit.node-z | A-own | seg25 | stall or refusal inside the check window | "Z" "0" -> "0" (wanted "0.5") in -1 ms [STALL: input #30 noteShellCommand refused: dispatch-failed (user window=fem3d-mo |
| 76 | edit.element-roll | A-own | seg25 | stall or refusal inside the check window | row /^col_20_l\b/ not selectable [STALL: input #34 interactionSelect refused: dispatch-failed (user window=fem3d-model)  |
| 77 | edit.element-kind | A-own | seg25 | stall or refusal inside the check window | field Kind missing [STALL: input #37 interactionSelect refused: dispatch-failed (user window=fem3d-model) — original-tur |
| 78 | edit.element-start | A-own | seg25 | stall or refusal inside the check window | field Start missing [STALL: input #40 interactionSelect refused: dispatch-failed (user window=fem3d-model) — original-tu |
| 79 | edit.element-end | A-own | seg25 | stall or refusal inside the check window | field End missing [STALL: input #43 interactionSelect refused: dispatch-failed (user window=fem3d-model) — original-turn |
| 80 | edit.element-material | A-own | seg25 | stall or refusal inside the check window | field Material missing [STALL: input #46 interactionSelect refused: dispatch-failed (user window=fem3d-model) — original |
| 81 | edit.element-section | A-own | seg25 | stall or refusal inside the check window | no effect before timeout; via command; args=[j,iz,iy,area,name]; execute 71689 ms; console errors 0 [STALL: input #49 no |
| 82 | edit.material-name | A-own | seg25 | stall or refusal inside the check window | no tree row / Material$/ [STALL: [os-shell] tree window refresh failed Error: original-turn.native-return-refused: autho |
| 83 | edit.material-e | A-prior | seg25 | same page session as an earlier stall (edit.node-y); no reload since | no tree row / Material$/ |
| 84 | edit.material-g | A-prior | seg25 | same page session as an earlier stall (edit.node-y); no reload since | no tree row / Material$/ |
| 85 | edit.material-nu | A-prior | seg25 | same page session as an earlier stall (edit.node-y); no reload since | no tree row / Material$/ |
| 86 | edit.material-rho | A-prior | seg25 | same page session as an earlier stall (edit.node-y); no reload since | no tree row / Material$/ |
| 87 | edit.section-name | A-own | seg25 | stall or refusal inside the check window | no tree row / Section$/ [STALL: [os-shell] tree window refresh failed Error: original-turn.native-return-refused: author |
| 88 | edit.section-area | A-prior | seg25 | same page session as an earlier stall (edit.node-y); no reload since | no tree row / Section$/ |
| 89 | edit.section-iy | A-prior | seg25 | same page session as an earlier stall (edit.node-y); no reload since | no tree row / Section$/ |
| 90 | edit.section-iz | A-prior | seg25 | same page session as an earlier stall (edit.node-y); no reload since | no tree row / Section$/ |
| 91 | edit.section-j | A-prior | seg25 | same page session as an earlier stall (edit.node-y); no reload since | no tree row / Section$/ |
| 92 | edit.support-node | A-own | seg25 | stall or refusal inside the check window | field Node missing [STALL: input #53 interactionSelect refused: dispatch-failed (user window=fem3d-model) — original-tur |
| 93 | edit.support-tx | A-own | seg25 | stall or refusal inside the check window | field Tx missing [STALL: input #56 interactionSelect refused: dispatch-failed (user window=fem3d-model) — original-turn. |
| 94 | edit.support-ty | A-own | seg25 | stall or refusal inside the check window | field Ty missing [STALL: input #59 interactionSelect refused: dispatch-failed (user window=fem3d-model) — original-turn. |
| 95 | edit.support-tz | A-own | seg25 | stall or refusal inside the check window | field Tz missing [STALL: input #62 interactionSelect refused: dispatch-failed (user window=fem3d-model) — original-turn. |
| 96 | edit.support-rx | A-own | seg25 | stall or refusal inside the check window | field Rx missing [STALL: input #65 interactionSelect refused: dispatch-failed (user window=fem3d-model) — original-turn. |
| 97 | edit.support-ry | A-own | seg25 | stall or refusal inside the check window | field Ry missing [STALL: input #68 interactionSelect refused: dispatch-failed (user window=fem3d-model) — original-turn. |
| 98 | edit.support-rz | A-own | seg25 | stall or refusal inside the check window | field Rz missing [STALL: input #71 interactionSelect refused: dispatch-failed (user window=fem3d-model) — original-turn. |
| 99 | edit.solid-name | A-own | seg25 | stall or refusal inside the check window | row /^sol1\b/ not selectable [STALL: input #74 interactionSelect refused: dispatch-failed (user window=fem3d-model) — or |
| 100 | edit.solid-axis | A-own | seg25 | stall or refusal inside the check window | field Axis missing [STALL: input #77 interactionSelect refused: dispatch-failed (user window=fem3d-model) — original-tur |
| 101 | edit.solid-base | A-own | seg25 | stall or refusal inside the check window | row /^sol1\b/ not selectable [STALL: input #80 interactionSelect refused: dispatch-failed (user window=fem3d-model) — or |
| 102 | edit.solid-height | A-own | seg25 | stall or refusal inside the check window | row /^sol1\b/ not selectable [STALL: input #83 interactionSelect refused: dispatch-failed (user window=fem3d-model) — or |
| 103 | edit.solid-layers | A-own | seg25 | stall or refusal inside the check window | row /^sol1\b/ not selectable [STALL: input #86 interactionSelect refused: dispatch-failed (user window=fem3d-model) — or |
| 104 | edit.solid-mesh | A-own | seg25 | stall or refusal inside the check window | row /^sol1\b/ not selectable [STALL: input #89 interactionSelect refused: dispatch-failed (user window=fem3d-model) — or |
| 105 | edit.solid-material | A-own | seg25 | stall or refusal inside the check window | field Material missing [STALL: input #92 interactionSelect refused: dispatch-failed (user window=fem3d-model) — original |
| 107 | edit.load-nodal-value | A-own | seg26 | stall or refusal inside the check window | "Value" "-5000" -> "-5000" (wanted "7000") in -1 ms [STALL: [os-shell] command stalled: fem patchLoad has held fem#1's l |
| 108 | edit.load-nodal-dof | A-own | seg26 | stall or refusal inside the check window | "Degree of Freedom" "Tz" -> "Tz" (wanted "Tx") in -1 ms [STALL: input #10 patchLoad refused: dispatch-failed (user windo |
| 109 | edit.load-nodal-node | A-own | seg26 | stall or refusal inside the check window | "Node" "n20_l1" -> "n20_l1" (wanted "n00_g") in -1 ms [STALL: input #11 patchLoad refused: dispatch-failed (user window= |
| 110 | edit.load-area-pressure | A-own | seg26 | stall or refusal inside the check window | row /@ sol1/ not selectable [STALL: input #12 interactionSelect refused: dispatch-failed (user window=fem3d-model) — ori |
| 111 | edit.load-member-wx | A-own | seg26 | stall or refusal inside the check window | precondition: member load row never appeared after addMemberUdl (; via command; args=[caseId,wz,wy,wx,elementId]; execut |
| 112 | edit.load-member-wy | A-own | seg26 | stall or refusal inside the check window | precondition: member load row never appeared after addMemberUdl (; via command; args=[caseId,wz,wy,wx,elementId]; execut |
| 113 | edit.load-member-wz | A-own | seg26 | stall or refusal inside the check window | precondition: member load row never appeared after addMemberUdl (; via command; args=[caseId,wz,wy,wx,elementId]; execut |
| 114 | edit.loadcase-name | A-own | seg26 | stall or refusal inside the check window | row /^Dead Load\b/ not selectable [STALL: [os-shell] tree window refresh failed Error: original-turn.native-return-refus |
| 115 | edit.loadcase-selfweight | A-own | seg26 | stall or refusal inside the check window | row /^Dead Load\b/ not selectable [STALL: [os-shell] tree window refresh failed Error: original-turn.native-return-refus |
| 116 | edit.combination-name | A-own | seg26 | stall or refusal inside the check window | row /^ULS\b/ not selectable [STALL: [os-shell] tree window refresh failed Error: original-turn.native-return-refused: au |
| 117 | edit.combination-term | A-own | seg26 | stall or refusal inside the check window | row /^ULS\b/ not selectable [STALL: [os-shell] tree window refresh failed Error: original-turn.native-return-refused: au |
| 159 | act.setActiveExample | A-own / B? | seg29 | Demo restore waited 1002 s behind an in-window noteShellCommand stall; House step logged 25 errors 'runtime live cleanup faulted' (checks-model.mjs:286-296) | baseline Demo: effect after 8010 ms; via command; args=[exampleId]; exampleId=Demo; execute 13034 ms; console errors 0 / |
| 177 | res.loop | A-own | seg33 | stall or refusal inside the check window | Loop:Loop / Ping-Pong:Loop [STALL: [os-shell] command stalled: fem setResultAnimation has held fem#1's lane for 5000 ms  |
| 178 | res.waveform | A-prior | seg33 | same page session as an earlier stall (res.loop); no reload since | Ramp:Ramp / Sine:Ramp |
| 179 | res.phase | A-prior | seg33 | same page session as an earlier stall (res.loop); no reload since | phase 0.51 -> 0.5 imageChanged after -1 ms |
| 181 | res.resolve-after-edit | A-prior | seg33 | same page session as an earlier stall (res.loop); no reload since | row /^sc3\b/ not selectable; pending seen after -1 ms; solved after 4 ms; caption="Case: dead" |
| 182 | res.error-caption | A-own | seg33 | stall or refusal inside the check window | refusedKept=false; no tree row / Material$/; solved again after 2 ms "Case: dead"; valid edit false inspection field "Yo |
| 184 | io.export | A-prior | seg33 | same page session as an earlier stall (res.loop); no reload since | no download event |
| 186 | io.import-archive | A-prior | seg33 | same page session as an earlier stall (res.loop); no reload since | no exported archive (io.export failed or not run) |
| 187 | clip.copy-paste | A-own / B? | seg33 | hard stall 'stayed pending for 16384 turns' plus shell.documentTransfer.export-failed; cut-paste later passes in the same segment (checks-core.mjs:642) | copy: ; via palette; args=[]; execute 1501 ms; console errors 0 / paste: no effect before timeout; via palette; args=[an |

## Prioritized list of independent defects (B and C)

Ordered by impact on the matrix verdicts. Each item names the check file and lines involved.

1. **B, product: command-lane stalls (highest impact).** Operations `canvasPointerDown/Up/Move`, `interactionSelect`, `hostEvent`, `patchNode`, `patchLoad`, `patchCombination`, `setResultAnimation`, `noteShellCommand` hold the fem#1 lane for 5000 ms or longer, with "ingress command-pending, 0 acknowledgements pending". The wait can last 150 to 1000 s and the banner "later input waits for it" stays up. Evidence: the first-stall rows in the root table above; `plugin.command-stalled ... stayed pending for 16384 turns` (2D 4 rows, 3D 82 rows). Files: product plugin code, not under `matrix-v3/`.
2. **B?, product: 3D Transform toggles Rotate, Scale Axes and Uniform Scale do not change the gizmo image.** With an element selected, the Move and Move Planes toggles change the image in the same fresh session (`3d.util.option-move`, `option-move-planes`, PASS, `imageChanged=true`), while the three failing toggles report `imageChanged=false` (`3d.util.option-rotate`, `-scale-axes`, `-uniform-scale`). A two-node Rotate toggle did change the image in `3d.gumball.rotate-small` (handle found via `handleOf`). Probe: capture the gumball clip before and after the Rotate toggle with an element selected and with two nodes. Check: `checks-core.mjs:373-391`, `lib.mjs:384-396`, screenshot `3d/shots/3d.util.option-rotate.png`.
3. **B?, product: 3D copy/export path.** `3d.clip.copy-paste`: copy executes, then `shell.documentTransfer.export-failed` and the paste has no effect. Copy works in 2D (`2d.clip.copy-paste` PASS), and `3d.clip.cut-paste` PASSes later in the same segment, so the 3D copy path is suspect as well as the stall. Check: `checks-core.mjs:642-647`.
4. **B?, product: example switch in 3D.** `3d.act.setActiveExample`: the House switch logs 25 console errors (`runtime live cleanup faulted for instance 1: a prior step outcome faulted or was cancelled`), which makes the check fail, and the restore to Demo never takes effect (1002 s wait behind a `noteShellCommand` stall). The fault may be a consequence of the earlier soft stall (`act.setResultDisplay` in the same segment). Check: `checks-model.mjs:286-296`.
5. **C, harness: no reset after a stall (highest C impact).** Only `timeout after` and `fresh` trigger a reload (`run.mjs:69`), and `healthy()` ignores the banner (`lib.mjs:108-112`). Fix: poll for the banner (or for `command stalled`) before each check and reload if present, or reload after any check that shows a stall. Mark the edit, res and io checks `fresh`. This alone would turn about 100 cascaded FAILs into real verdicts.
6. **C, harness: stall banner not detected downstream.** `stallBand()` (`lib.mjs:40`) matches `has not answered ".*" for \d+ s` with ASCII quotes, while the banner in the screenshots renders typographic quotes. Result: rows such as `2d.edit.node-y` and `3d.edit.material-e` show `stall=false` while the banner is visible. Verify with `get_page_text` on a poisoned session, then widen the regex.
7. **C, harness: `sel.ctrl-subtractive` depends on the previous check's selection.** `checks-core.mjs:254-258` requires `before.length >= 2` but never selects it. After `sel.shift-additive` times out, the reload clears the selection, so the check fails with `before=[]`. Fix: select A and then Ctrl+click B inside the check.
8. **C, harness: flaky gumball handle detection.** `2d.gumball.rotate-small` fails with "no gumball handle found" in a fresh session, although the rotate ring is drawn (`2d/shots/2d.gumball.rotate-small.png`) and the identical path PASSes in `2d.gumball.rotate-large`. `handleOf` (`lib.mjs:384-396`) needs a diff within a 15 s window and returns null when it is empty. Fix: longer settle, or retry the on/off diff.
9. **C, harness: misleading geometry reporting.** When no node moves, `checks-core.mjs:448` sets `centroidShift=Infinity` and `:451` sets the factor range to `Infinity..-Infinity` (`Math.min` over an empty array). The verdict is right, but the text should say "0 nodes moved". Affects `2d.gumball.scale-uniform`.
10. **C, harness: export checks.** `io.import-archive` depends on `x.exported` from `io.export` (`checks-core.mjs:633-634`) and should be SKIP, not FAIL, when the export did not run. `io.export` waits only for a `download` event (`checks-core.mjs:618-622`). If the product saves through a file picker, no download event is emitted, so the check cannot pass. Not verified: the product export mechanism was not located in the time available.
11. **C, harness: 3D marquee gesture assumption.** `3d.sel.marquee` assumes Shift+drag is the 3D marquee (`checks-core.mjs:283-291`). `3d.sel.marquee-tiny` holds Shift with `keyboard.down` (`:299`) without a `finally`, so a failed drag leaves Shift pressed for the next check.
12. **C, low: result combobox readback.** `pickOpt` (`checks-results.mjs:125`) and the phase check (`:132-136`) read values back after the stall; re-verify after fixing items 1 and 5.

## Caveats and recommended next steps

- A-prior and A-dep verdicts come from the replay of the reload policy. They are the expected outcome if the cascade model is right, but they are not verified. The cleanest test is a fresh-session rerun of the edit, res and io blocks, which needs a harness change (item 5). That rerun was not done here because the audit was read-only.
- Several 2D and 3D rows were recorded while the Model viewport was blank (`2d.io.export.png`, `3d.act.setActiveExample.png`, `3d.clip.copy-paste.png`). Whether that is a renderer defect after a stall or a capture artefact is open.
- The export mechanism (item 10) and the banner quote style (item 6) are the two facts most worth confirming first, because each one changes a verdict.
- Scripts used for this triage are in `triage-scripts/` under this ticket (`classify-fails.mjs`). Run as `node triage-scripts/classify-fails.mjs <matrix-v3 dir> <2d|3d> <results.jsonl>`.

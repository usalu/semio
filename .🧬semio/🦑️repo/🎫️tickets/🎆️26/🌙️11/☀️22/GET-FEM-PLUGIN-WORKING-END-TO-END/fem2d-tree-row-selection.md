# 🌲 FEM 2D: edit rows "row / Material$/ not selectable" (2026-11-30 19:20)

## Verdict
Case (b), a product defect. It is not a harness bug. It is the already known post-edit selection wedge. It is not new and not caused by a peer's label or grouping change.

## Harness path
`lib.mjs` `editField` calls `selectRow`. `selectRow` returns `ok:false` with no `why` when the entity id never changes after 3 click attempts of 15 s each. `editField` then reports `row <re> not selectable`. The "~50 s" is that retry budget. It is not a missing-row failure: a missing row gives `no tree row <re>`.

## Evidence (probe `matrix-v3/treesel-probe.mjs`, wasm 17:36, headless, 2D :6086)
- Rows render and are role-based. The Artifact tree shows `button` group headers (`NODES (12)`, `ELEMENTS (9)`, `Materials` after expand) and `treeitem` rows (`n1 · (0.00, −4.00) Node`, `e3 · Beam n1 → n2 Element`, `Steel S235 · E 210 GPa Material`). Labels and grouping match `apps.mjs` (`material: / Material$/`). `expandGroup("Materials")` returns true and `findRow` finds the Material row in 1 s.
- Control (no edit, `none`): clicking the Material row changes the selection from SUMMARY to `MATERIAL | ID steel` within 5 s. Console shows only `[TRACE] typed-operation slots` and the expected `fem2d.session-cancelled`.
- Two consecutive edits of `e5` (`Start` -> n1 in 0.6 to 1.4 s, `End` -> n2 in 10.3 to 10.6 s), then click the Material row, which is found and clicked without error: the selection stays `ELEMENT | ID e5` for all 40 s polled (runs `two.log` and `two2.log`, both identical). With the matrix's 3 attempts the wait is about 50 s.
- Console during the wedge: no error, no page error. The only lines are `[TRACE] typed-operation slots ... live=0/64`, `publishing outbound=false open=false rows=0 wire=false` and `[RHDBG-FAIL] fem2d.session-cancelled` (the superseded solve's cancel, benign). Main thread responsive; inspector inputs on the same entity still work.
- A single edit does not wedge (see `fem2d-inspection-edit.md`). The matrix log shows the same pattern: `edit.node-x` and `edit.node-y` and the element rows pass, then every selecting row fails.

## Root cause (from existing investigation, not re-derived)
Two consecutive edits leave the superseded solve's retained payload, and the tool cancellation cleanup (maintenance stage 18, `live_cleanup_awaits_custody`), pending. The later `interactionSelect` waits behind that backlog, which the host retires one unit per call. Details: `fem2d-inspection-edit.md` (law `a_selection_after_two_consecutive_element_edits_settles_2d`, red, with the fixture caveat that its pump did not deliver `JobCompleted`) and `framework-bulk-retirement.md` (bulk cold-run retirement for lists and the built render tree landed natively, payload retirement not changed). The status of 13:30 (`📊️status-2026-11-30-1330.md`) lists this as the main remaining defect. Whether the 17:36 wasm contains the bulk-retirement changes is not established here. The wedge is still reproduced on it.

## Fix
None applied. A harness change cannot help: selection really never lands, and a role/aria rewrite or a longer wait would only hide the product wedge. A product fix needs the retirement owner's work (superseded solve payload bulk retirement and the custody question) plus a wasm rebuild. I did not duplicate that owner's in-flight edits.

## Files
- New: `matrix-v3/treesel-probe.mjs` (modes `none`, `one`, `two`; prints tree rows, selection timeline, writes console to `🗑️generated/treesel/console-<mode>.txt`).
- Evidence: `🗑️generated/treesel/{none,two,two2}.log`, `console-none.txt`, `console-two.txt`.
- No product or harness file changed. No cargo build run.

## Verification
Probe runs above only. The `--only edit.material-name,...` harness run was not made: it would wedge by the same cause and take about 3 minutes per row on a server the coordinator's matrix is using.

NOT READY: product wedge (selection after two consecutive edits), needs the retirement and custody fix plus a wasm rebuild.

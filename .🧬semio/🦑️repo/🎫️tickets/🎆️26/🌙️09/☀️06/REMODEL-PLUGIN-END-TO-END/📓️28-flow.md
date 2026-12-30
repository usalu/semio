# 🛤️ Flow: from imported photos to a finished model, 28 December 2026

## Done (QA 9 to 14)

- QA 9: the Model window shows "Create model" / "Modell erstellen" (primary) with three preset buttons and their time, after an import. Import photos is the primary import button.
- QA 10: new declared property of a tool run, `finalization: explicit | automatic` (`ToolRunDefinition::accepts_automatically`). Reconstruction is automatic; the finalize is the existing one batched edit. Afterwards the window offers Export, Edit, Choose more detail, Run again, Close. Mesh edit stays explicit.
- QA 11: the run publishes elapsed seconds and a percent that never falls; stage weights measured on the candidate (24 photos, Fast preview, 239 s). Window shows percent, elapsed, remaining, Pause, Cancel. Counter limit 9 -> 12.
- QA 12: five plain stages with ticks and one line; `surface: windows` folds counters and each different step line into a closed "Details", drops Step, offers Finalize only while a complete run is held, and the React and wgpu shells do not open the panel for it. Stage names and reason sentences without internal words. Blurred, unreadable and unplaced pictures are recorded as quality-report warnings and named by the advice.
- QA 13: clouds without photo colours are drawn in a mid blue, dense points 3 px, camera dots 6 px.
- QA 14: verdict (good, fair, poor) with share of pictures used, share of the circle covered, average error and up to three pieces of advice; four capture tips before the import and after a failed run.

## Changed files

Same hunks in R and L unless noted.

- Framework: `⏯️tool-run` (definition, exports, schema, `TOOL_RUN_COUNTERS_MAX` in Rust, TS and the lifecycle fixture), generated manifest TS type, every `ToolRunDefinition` literal (two new default fields), plugin `⏯️tool-run` (`🪧️panel-groups`, `🎟️job-admission-and-finalize-turn`), wgpu `🧾️panel-records`.
- Plugin: `🧵️reconstruction-session` (run contract, run job, products, `🔣️.json`, new `📈️run-progress` with test and fixture), `🧰️kit/🧭️guidance` (verdict, orbit share, rejected pictures; new cases and `🔄️orbit.json`), Model window (new `🏗️run-view` with test and fixture), Frames window, artifact editor, `🚪️io/🔎️preview`, synthetic-orbit example tests (no manual finalize).
- Shell (P and L): `🛠️ShellHelpers/⏯️tool-run-panel` (+ test case), `🗣️Interpreter/🔤️display-views` (strong buttons).

## Live run on 51701: Model window stayed on "Create model"

Cause (read in code, not reproduced in a browser): window renders never bind `ArtifactView::tool_run()`. They bind `tool_run_poll()` (identity, state) and `original_tool_run()` (progress). The run view read the first, so it always got none. Fixed in the artifact editor (`shown_run`) and `🏗️run-view` (`RunState`).

Also changed: at most three lines during a run (five stages on one line; current line with percent and times beside Pause and Cancel; thin bar) and after it (verdict with measures, one piece of advice, next steps). The "no mesh" note and the point legend are hidden while the run view is shown. It is still a block above the 3D view, not an overlay over it: the UI contract was not checked for overlay support.

New law `the_model_window_follows_the_run_through_its_states` in the synthetic-orbit example tests (idle, running, paused, applied, on a real run). NOT RUN.

## Verification state

- Ran: Vitest `tool-run-panel` in L, 4 of 5 pass including the new quiet-run case. The one failure is a stale progress text in `panel-running.json` ("0 units" against "Units: 0"), untouched by this work.
- Seen in another agent's build log (`28/restore/build.log`, 02:25): `editor-kit`, `session` and `modes` compiled in R with the changes made up to then, warnings only. The coordinator reports the served build shows the start area.
- NOT compiled: the latest fix (artifact editor, run view, window), all new Rust tests and the adjusted synthetic-orbit tests. My own native builds never got the turn lock; disk was at 200 MB at the end, so I removed my queued build.
- NOT compiled in L at all. No component built, no browser run of the fix.
- Unverified: preset times (Balanced about 6 min is from a run that the browser ended in the depth stage; the finest preset was not measured); `panel-groups` Details has no Rust test of its own; verdict thresholds are chosen, not calibrated; point colours in light and dark not looked at.
- Not done: photo colours for the live cloud (needs an engine accessor); the mesh-edit and other tools keep the explicit finalize.

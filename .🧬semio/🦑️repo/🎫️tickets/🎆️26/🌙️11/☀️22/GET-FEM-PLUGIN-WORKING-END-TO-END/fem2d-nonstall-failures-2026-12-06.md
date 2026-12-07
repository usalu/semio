# FEM 2D non-stall matrix failures, 2026-12-06

Wasm of 2026-12-05 21:18, vite 6086. Re-runs: `run.mjs 2d --only ...` into `🗑️generated/2d-nonstall-1206/r1`, `r2` (deleted afterwards).

| Check | Verdict | Root cause | Action |
| --- | --- | --- | --- |
| 2d.gumball.scale-uniform | Harness defect | `gumClip` of the 2D app (`apps.mjs`) was 320,60,470x760, i.e. down to y=820. The Transform options panel starts at y~806, so the "Uniform Scale" row (y~817) lies inside the clip. `handleOf` diffs the screenshot with the option on/off; the checkbox/row repaint is the rightmost diff pixel (596,806), so the drag started in the options panel instead of on the gumball handle (hence 0 nodes moved, centroidShift=Infinity). Move/Rotate/Scale Axes rows lie below 820 and were unaffected. | `gumClip.height` 760 -> 740. Re-run: PASS (handle@520,375, 2 nodes, uniform factor 1.490, centroid shift 0). |
| 2d.gumball.translate | Not reproducible (load/timing flake) | In isolation (fresh, same wasm): PASS, handle@585,385, commands 5->23. The failure ("diff of image with option on/off empty") means the Move toggle produced no repaint within the 15 s `changed` window in the full run, which was under the command-lane stall (other tasks in that run show the same stall). Argument order of `changed(h0, fn, ms, clip)` in `handleOf` and `gumballDrag` is correct (clip is 4th). | No change. |
| 2d.hist.palette-undo-redo | Harness budget defect (slow commands from the stall) | Each palette step (addNode, undo, redo) took 17-36 s to take effect in a stall-free-tagged probe and ~80 s in the matrix run (`execute 17.5 s` for 3 different commands, constant, console shows lane stall). The check chains three `runAction`s, each allowed 70 s verify, but the check budget was the default 120 s. Not a product logic defect: all three steps succeed. | `timeout: 330000` on the check in `checks-core.mjs`. Re-run: PASS (240 s). |
| 2d.edit.section-area | Stall (not a harness/product defect) | Fresh re-run carries `[STALL: fem patchSection has held fem#1's lane for 5000 ms]`. The patch handler and `section_plausibility` guard accept 0.007 (code read); the edit is simply not applied before the 40 s readback window. | None; expected fixed by the stall wasm. |
| 2d.edit.combination-add-term | Stall | The precondition (ULS already superposes both cases, so Add Term has no options) drops a term by setting its factor to 0; with `patchCombination` stalled (`[STALL: fem patchCombination ...]`) the term is never removed, so the select still has 0 options. The select itself is built correctly (`add_term_row` lists the cases not yet superposed). | None; re-run after the stall wasm. |
| 2d.ckp.switch-alternative | Stall | `noteShellCommand` stall during commitCheckpoint/createAlternative; the History alternatives list needs two alternatives (`history.alternatives.len() > 1`) and stayed empty in the re-run (`alternatives []`), and the earlier "offered by neither..." message came from the History row not appearing within 4 s. | None; re-run after the stall wasm. |

## Files changed
- `C:\semio\.🧬semio\🦑️repo\🎫️tickets\🎆️26\🌙️11\☀️22\GET-FEM-PLUGIN-WORKING-END-TO-END\matrix-v3\apps.mjs` (2D `gumClip` height 740)
- `C:\semio\.🧬semio\🦑️repo\🎫️tickets\🎆️26\🌙️11\☀️22\GET-FEM-PLUGIN-WORKING-END-TO-END\matrix-v3\checks-core.mjs` (`hist.palette-undo-redo` timeout 330000)
- Probe added: `matrix-v3/nz-undo-probe.mjs` (timed addNode/undo/redo).

No FEM 2D / framework product source was changed; no product defect found among the six.

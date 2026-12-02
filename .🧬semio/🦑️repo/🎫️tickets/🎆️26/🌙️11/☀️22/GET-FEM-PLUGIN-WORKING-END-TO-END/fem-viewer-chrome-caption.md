# Viewer chrome and caption failures (smoke report on the 02:41 wasm)

## Root cause
Both reported failures came from a stale harness. `🗑️generated/matrix-v3/report-smoke.md` was produced by the earlier `checks-viewer.mjs`. That version treated any enabled `/^Actions/` button as editor-only chrome, and it read the caption through the legacy path, so an empty caption passed in 2D and failed in 3D. The product is correct:
- The viewer shell always renders the framework Actions entry. It holds only the read-only framework verb `Copy`. Export and Import Document are likewise allowed read-only verbs.
- No editing action is registered, and no Inspection panel or Results window exists.
- `Utilities` is present but disabled. That is acceptable: it is the framework control and it is not enabled.
- The live caption in both viewers reads `Case: dead` once the analysis exists.

## Fix and files changed
No product, Rust or wasm change. `matrix-v3/checks-viewer.mjs` already has the corrected assertions, and I changed nothing:
- `viewer.no-editor-chrome` opens the Actions palette and fails on any entry that is not read-only (`Copy`, Export/Import Document, in EN and DE). It also fails on an enabled Utilities or Inspection button and on a Results tab.
- `viewer.caption` is strict in 2D and 3D: it requires `/^(Case|Lastfall): /`.

The stale `report-smoke.md` is superseded by the live rows below. `feature-matrix-v3.md` already shows these rows as PASS.

## Laws run (live on 6088 and 6089, `node matrix-v3/run.mjs <app> --only viewer.no-editor-chrome,viewer.caption`)
- viewer2d.viewer.no-editor-chrome: PASS (`enabled editor-only controls=[] present-but-disabled=[/^Utilities/] palette=[Copy] editing=[]`)
- viewer2d.viewer.caption: PASS (`caption="Case: dead"`)
- viewer3d.viewer.no-editor-chrome: PASS (same observation as 2D)
- viewer3d.viewer.caption: PASS (`caption="Case: dead"`)

The `--only` ids carry no app prefix (use `viewer.caption`, not `viewer2d.viewer.caption`). With the prefix the run executes only the boot row.

No private `C:\t` dirs were created.

READY

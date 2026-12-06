# Selection / Utilities / Gumball / Checkpoints triage, 2026-12-05

Scope: FEM editor browser failures of the full-1205 matrix run (2D at :6086, 3D at :6087). No source file was changed.

## Headline

None of the groups is a stale matrix check, and none is a separate product regression in the FEM plugin, the Canvas2dHost or the pointer lane. They all fail from the same cause: the guest command stall, which the full-1205 premise ("fails before any console error") hides, because the stall is reported as a console WARNING and a UI band, not as an error.

Evidence:

- Every failing run's screenshot or console carries the stall band, for example `semio · fem · fem2d has not answered "Canvas Pointer Down" for 6 s` (full-1205 `2d.sel.shift-additive.png`), `"Canvas Pointer Move" for 82 s` (full-1205 `2d.sel.marquee.png`), `"Note Shell Command"` (tri2 `2d.ckp.switch-alternative.png`).
- The page console warning gives the stage of the stuck turn: `[os-shell] command stalled: fem canvasPointerDown has held fem#1's lane for 5000 ms (stage: continuation 2902/16 (guest status more-work, ingress command-pending, 0 acknowledgements pending))`. The same for `canvasPointerMove` at `2522/16`. The guest keeps answering `more-work` for thousands of slices of one pointer command (`🚚️handle-turn-drive/🟦️.ts` continuation loop), so the lane is held and every later input (picks, shift-clicks, option toggles, History row clicks) queues behind it. After 100+ s it is still stuck; CPU is idle, so this is not a spin.
- A pointer command only reads the document snapshot (`canvas-pointer-down/🦀️.rs`: `ArtifactView<Fem2dSnapshot>`), which matches the known edit-command stall in the framework snapshot-read code. That is owned by another agent, so I did not touch it.
- It is not deterministic per check: on a fresh page most of these pass in isolation; after a few selection commands the lane stalls.

Isolated re-runs (fresh page, each check alone or in a short list; results in `🗑️generated/tri1`, `🗑️generated/tri2`, and a live driver session):

| Check | Isolated result |
|---|---|
| sel.shift-additive | PASS (selected=[ridge,p0_l2], 1.3 s) |
| sel.ctrl-subtractive | PASS (B removed, A kept) |
| sel.lasso | PASS (20 selected) |
| sel.marquee | PASS on a fresh page with a manual drag (20 selected, about 3.5 s after mouse-up); FAIL in tri1 right after the shift/ctrl checks (guest stalled) |
| util.option-scale-axes | PASS (1583 -> 1295 -> 1584) |
| util.option-uniform-scale | FAIL: off 1583 -> 1535, re-check 1861 (settle never converged while a render was held) |
| gumball.undo-step | FAIL, but meaningless in isolation: no drag preceded it (commands 5 -> 5); in the full run it follows gumball.translate and the Ctrl+Z queued behind a stalled lane |
| gumball.scale-axis | FAIL: `handleOf` found no diff after 15 s waits (config toggles did not repaint in time; stalled lane) |
| ckp.switch-alternative | FAIL: stall band on "Note Shell Command"; alternatives [] |
| ckp.checkout | FAIL: Command panel row for addNode not reachable within 8 s; lane stalled |

A manual repro with a driver session also showed: marquee drag (20 entities selected) -> switch to Direct Select -> a plain click hangs on `Canvas Pointer Down` for 100+ s.

## Per-group verdict

| Group | Verdict |
|---|---|
| 2D sel.shift-additive / ctrl-subtractive / shift-ctrl-invertive / mode-additive / mode-invertive | Stall (not stale, not a selection regression). Pass in isolation. |
| 2D sel.marquee / sel.lasso | Stall. The marquee guest logic (`canvas-gesture/🦀️.rs`) is correct; with a live lane both marquee and lasso select 20 entities. Note a latent trap, not the cause: while the guest has not yet re-rendered the utility meta layer, `leftDragPans` is still true for Direct Select and a left drag pans the camera (tri1 screenshot showed the view shifted by exactly the drag delta). |
| 2D util.option-scale-axes / option-uniform-scale, gumball.scale-axis / scale-uniform | Stall. The option toggles are guest config commands; the matrix reads the image 15 to 20 s after the click, and the repaint is held behind the stuck lane. `option-scale-axes` passes alone. The Rust gumball (`🕹️interaction/🧭️gumball/🦀️.rs`) is unchanged since 11-28 and the Canvas2dHost gumball/session commit of 12-02 only renames the camera-change origin. |
| 2D gumball.undo-step | Stall in the full run; also order-dependent (needs the preceding gumball.translate drag). |
| 2D ckp.switch-alternative | Stall. The note `arg alternativeId missing` is harmless: the History surface has no arg form by design (`argIds` returns [] for `kind: history`); the row is chosen through the `framework.history.alternative.<id>` id. The real failure is that the switch never takes effect before the 30 s timeout. |
| 2D ckp.checkout | Stall. |
| 3D sel.click-replace, hist.palette-undo-redo, ckp.checkout (120 s timeouts); ckp.switch-alternative (alternatives []) | Stall (these time out, which matches a held lane). The rest of 3D selection (shift, ctrl, invertive, marquee) passed in the same run. |
| 3D util.option-rotate / scale-axes / uniform-scale, gumball.plane | Not stale: 3D gumball.rotate/scale-axis/scale-uniform PASS in the same run (handles exist), so the failing checks are the "image changes after toggle" probes missing the repaint inside the wait; gumball.plane's `handleOf` has the same dependency. Same stall family; not separately fixed. |

## What I did not change and why

- No matrix check was updated: nothing shows the product behavior changed intentionally. Loosening waits would only mask the stall.
- No product code was changed: the cause is in the guest command turn/snapshot-read path another agent is fixing. No wasm rebuild is required by this triage.

## Follow-ups worth doing once the stall fix lands

1. Re-run the full matrix 2D then 3D (not concurrently; a 3D run by another agent was in progress while tri2 ran) and expect these groups to pass without edits.
2. Make the matrix flag stalls: `lib.mjs` `consoleSince` ignores warnings, so a stalled lane shows as a bare timeout. Treating `[os-shell] command stalled` (and the `has not answered` band) as a distinct failure reason would have pointed at this cause on 12-05 directly.
3. Optional hardening: `util.option-*` and `handleOf` could wait for the stall band to disappear before sampling the image.

## Files

- Report: this file.
- Added (input script, keep): `matrix-v3/st-driver.mjs` (persistent 2D driver on port 6292, POST a JS body to run with `x`, `app`, `page`, `shot`).
- Generated evidence: `🗑️generated/tri1`, `🗑️generated/tri2` (delete when done).

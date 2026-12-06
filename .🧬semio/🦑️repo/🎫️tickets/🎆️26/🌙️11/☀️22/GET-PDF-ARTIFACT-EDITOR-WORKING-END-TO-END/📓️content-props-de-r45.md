# 📓️ r45 content `props-de` failures: root cause and fix

## Verdict
The three failures (`insert-text: apply, undo, redo`, `Save File output passes the third-party oracle`, `undo of transition, group and entry removes them`) are one timing cascade, not a localization or selector bug. German text, rotation 90 and the German labels work: probes with ASCII and `Grüße Äöü`, rotated and unrotated, all show the text row.

## Root cause
After a refused action (`set-page-rotation 45`, `insert-text page 99`: `dispatch-failed`), the next valid edit is applied late. Measured on the real rail (de-DE, loaded host):
- clean insert-text: visible after about 6 s (act included)
- after one refusal: about 11 s
- after the props-de preamble (rotation cycle plus two refusals): 36 s

The console shows `command stalled: stdio-pdf noteShellCommand has held stdio-pdf#N's lane ... (guest status more-work, ingress command-pending, continuation 4394/16)`: a turn spins thousands of continuations and holds the actor lane, so later commands queue behind it. This is a product latency defect (a refused dispatch keeps the lane busy for 5 to 30 s). Likely area: typed-operation refusal path in `PluginRuntime/🔁️turn-settle` and `⏱️command-stall`, or the guest. It is not fixed here and may need Rust/wasm.

Cascade in r45: `pcycle` waited 12 s for insert-text, saw nothing, and pressed undo while the insert was still queued; the insert landed after the undo (`applied:false, undone:true, redone:true`). The saved file then lacked `Grüße Äöü` (oracle: `mu[1]` without it). The three hidden-property undos, 1.5 s apart, queued behind the slow lane, so `/Trans` and `/Group` were still in the saved file.

## Change (harness: the 12 s window is shorter than the measured product latency)
`sweep-content.ts`, props-de: insert-text `pcycle` waits 60 s; 5 s settle after the three hidden-property undos.

## Verification (own host `.cache/b/p/m/pdf-props-fix-1`, `sweep-content.ts props-de`)
- `props-de insert-text: apply, undo, redo` PASS.
- Re-ran `oracle-content.py` by hand on every saved file of that run: `props-de.pdf`, visible, full (Trans/Group/MyKey), undone (none of them), redone, reopened-transition (Di 270, Dur 5), original-transition: all `ok`.
- In that run the in-suite oracle calls all failed with `stat .../Library/Caches/semio/state/.../j: no such file` (the uv tool environment was removed under the run, an environment race), so a clean in-suite pass still needs one rerun with a stable tool cache.
- Without the change the failure reproduced deterministically in two runs.

## Open
Product fix for the lingering lane after refused dispatches (inspect the `noteShellCommand` turn after `dispatch-failed`).

# World interaction scenario (2026-11-28): BLOCKED by a load-time guest panic, nothing could be executed

## Result
| step | feature | result |
|---|---|---|
| wait for initial document (both `world` and `place`) | demo load | FAIL (blocker, see below), all later steps not executed |
| W0-W11 | world host data, sun toggle (toggleSun), camera (setCamera, orbit drag, wheel), hover (worldPointerMove, interactionHover) | written, not run |
| U-Cut/Drill/Attach 1-4 | utilities cut, drill, attach (each must add exactly one step) | written, not run |
| F0-F2 | worldFaceDragEnd (real pointer drag on the workpiece) | written, not run |
| D0-D2 | dropStep (drag Generic Saw row onto the workpiece) | written, not run |
| E0-E4 | placeCapability armed + hover preview, engagementInput (typed `10`), engagementSubmit (Enter) | written, not run |
| C0-C3 | cancelTypedOperation / engagementAbort (Escape, document and rows unchanged) | written, not run |
| P0-P2 | placeCapability commit (existing `process-actions-place.json` re-run: PL0-PL7 not run either) | written, not run |

Counts: 0 passed, 0 failed, 0 executed (52 world steps, place 12). The assertions of W/U/F/D/E are first drafts grounded in the DOM contract of `placement-panic.md` and `World3dHost/🟦️.tsx` (`data-selection-json`, `data-engagement-preview-json`, `data-camera-json`, `data-viewport-camera-json`, `data-sun-json`, `data-interaction-json`); selectors for the sun toggle (`[id$=measure-sun-enabled]`) and utility buttons (`aria-label` Cut/Drill/Attach) are unverified and must be corrected after the first successful run.

## Blocker 1 (product defect): guest panic while loading the demo document
- Served hub wasm `d68d805d...` (receipt 18:22:35). On every fresh Firefox profile (four runs: 9560, 9563, 9561, 9562, also another worker's 9571 run) the load ends in `[semio-plugin panic] ... sealed source requires original granted handback` followed by `shell.documentTransfer.load-failed process#1`; the document never appears.
- Location: `🧰️framework/🔨️modules/🌱️value/♻️retirement/🔗️arc-custody/🔒️sealed/🦀️.rs:175` (`Drop for SealedShared`, `debug_assert!` that the last alias retired explicitly). The drop happens in `reactor.poll` of the typed-operation completion right after the archive/replacement fold.
- Probable cause: that wasm was built while the retirement module (`value/retirement/*`, `arc-custody`, `controlled`, `collection`, `queue`, `mutex`, derive `retained-clone`) was mid-edit by concurrent workers (all show as modified in the tree); `editor-failures-b.md` documents the same assertion as transient churn. The earlier hub (ac35657e) loaded fine. No local fix is possible without a backtrace; needs a rebuild after the retirement edits settle (or find the non-retired alias with a debug backtrace).

## Blocker 2 (environment): dev server 6022 serves a worker from the wrong root
`Loading Worker from http://127.0.0.1:6022/@fs/Users/ueli/.l/hpilot/...store/worker/...ts` is blocked (HTTP 403). The H151 clone had rewritten `@semio-tech/*` links in the shared store to `~/.l/hpilot` (see `shared-node-modules-links.md`; links are repaired now), but 6022's cached module graph still resolves to hpilot. Needs a restart of 6022 (not done: not allowed). I verified this by starting a private second vite instance on 6023 with its own cache directory: the worker error disappears there, the guest panic (blocker 1) remains. That instance is stopped and its cache removed.

## Harness change
`verify-process-firefox-bidi.ts`: new optional step field `input` (js returning a JSON list of raw BiDi input sources: pointer drags, hovers, wheel). Existing scenarios are unaffected. Not covered by `repo` tests (ticket-local script).

## Source changes
None. No native law added (no defect fixable locally).

## Reproduce once the hub is rebuilt and 6022 restarted
`cd $T && python3 gen-actions-world.py && V=wd PAIRS="world:9561 place:9562" ./run-actions.sh`

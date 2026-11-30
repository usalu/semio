# 🚨️ Browser Crash in the Sourcing Journeys 2026-11-29

## Root cause
Not a product memory bug and not a Chromium flag. The warden ended the runner: `warden.log` has `cancelled browser pid 26298 (bun .../sourcing-journey, 1767 MB): it runs without a capacity grant and the host cannot carry it`. The `de: journey` context failure followed because the browser tree was already gone. The `interaction selection lost reason=persist-skipped` console errors are a separate, earlier fault that did not crash anything (the same journey passes all steps when granted).

## Evidence of the fix
- Core journey en under `repo capacity run --memory=3000 --cpu=2 --`: 17 of 17 steps PASS, no warden cancel, no disconnect.
- Sampled tree (runner plus chrome-headless-shell, 5 s): peak 2547 MB total, renderer about 1800 MB, runner about 440 MB. Raw: `🗑️generated/browser-crash-rss.log`. The sampler also matches other agents' journey runners while queued, so the peak is an upper bound.
- `JOURNEY_MEMORY` default stays 3072 MB (measured 2547 MB x 1.2 = 3056 MB) in `run-all-journeys.sh`, which the coordinator already wrapped in `repo capacity run`.
- Warden: `unadmittedWardenRootsV1` treats a process as admitted when any ancestor holds a live grant, so chrome-headless-shell children of a granted runner are covered. No warden change needed.

## Changes
- `journey-kit.ts`: `page.on("crash")`, browser `disconnected` (unless the journey closes it itself), each recorded as an incident with the matching warden cancel line for the runner pid; a failing verdict `browser: lost during the journey` carries them in `<name>.json`.
- `browser-crash-rss.sh`: RSS sampler.

## Not run
The new crash/disconnect paths were not triggered (no crash happened); wasm rebuild not needed. Open: the unguarded `persist-skipped` selection fault is still unexplained.

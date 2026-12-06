# End-to-End Draw Interaction Latency (2026-12-06)

## Status: BLOCKED before measurement (no "now" numbers yet)

The probe is ready and untested against a live page. The draw dev server could not be started from the current tree. The blocker is in shared build tooling, not in today's draw changes.

## What was done

- Probe: `probe-end-to-end.mjs` (this folder). It is adapted from `DRAW-PLUGIN-END-TO-END/probe-latency.mjs`.
  - Measures "Add Ellipse", "Add Rectangle" and "Add Polygon": row ms and canvas ms, as in the baseline.
  - New: fill colour change. It selects the last shape row, sets `drawing-inspector.fillColor` to a new colour and presses Enter, then polls until the canvas pixels change. The selectors come from `journey-layers-arrange-28.mjs`.
  - New: rectangle pointer draw. It selects the `shapeRect` utility, then pointer down, 10 move steps, up; it measures from pointer up until the row appears and the canvas changes, and also records down-to-visible.
  - Runs `PROBE_RUNS` times (default 5) per interaction and prints median and p90. It also records page and console errors. Usage: `PROBE_ORIGIN=http://127.0.0.1:6064 PROBE_OUT=<file> bun/node probe-end-to-end.mjs`, from the repo root.
  - The canvas detection polls sha256 of a screenshot clip every ~20 ms, so each canvas number carries about 50 to 150 ms of screenshot overhead. The baseline polled every 100 ms.
- Server: `repo ./📜️script.ts dev playground draw react prototype` with `S_OS_PORT=6064` and `SEMIO_VITE_HMR=0`, detached with nohup. Port 6064 was free.
  - Attempt 1 (log `🗑️generated/e2e-dev-serve.log`): waited about 10 minutes for memory admission (spare -1.5 to -4 GB, other builds running). It rebuilt the stale descriptor emitter (about 28 minutes, 1,160 compiler units). Then it failed at the component driver stage.
  - Attempt 2 (log `🗑️generated/e2e-dev-serve2.log`): about 12 minutes of admission wait, then the same failure.
  - Both servers are gone. No process of mine is left running and port 6064 is free.

## Blocker

Both attempts exit with this error:

`Running broker schema differs from selected compiler source generation`

- It is raised by `requireAdmissionSchemaAtManifestV1`, in `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts` line 133.
- It is called through `requireNativeBuildSchedulerCompatibilityV1` from the component driver (`🔌️plugin/🏗️build/🧩️driver-stages`).
- The cause is a peer's uncommitted edit in the same crate. The working tree shows `🎟️admission/🧬️schema/🔣️.json` (+12/-2: unit history read limits, `retryWaitMilliseconds`, `osReserveMegabytes`, `graphPlanMegabytes`, a new guard text) and `🎟️admission/🔖️scheduler/🧬️schema/🔣️.json` (new `ProcessOwnerInputs`). The selected scheduler's schema copy (`native-build/🧬️schema/🔣️.json`, unchanged since Nov 14) no longer equals the TypeScript-side import.
- It is not caused by the optimizations of this ticket. The fix belongs to the peer that owns the admission and scheduler change: sync the schemas and rebuild the selected scheduler.
- I did not restart the shared scheduler or edit the peer's files. That would disrupt the 50+ machine replica and the other agents' builds.

## Baseline (from old documents)

| Interaction | Baseline | Source |
|---|---|---|
| Add Ellipse (stroked, rx 64, ry 48), to canvas | 20 to 30 s observed | `DRAW-PLUGIN-END-TO-END/geometry-cost-2026-11-24.md`, section 0 point 1 ("the observed 20 to 30 s"). The probe reading is in `probe-latency.mjs` and `probe-step-cost.mjs`; per-run numbers were not recorded in that doc. |
| Add Ellipse: guest work | about 1.3M to 2M outer iterations (estimate), about 1,230 guest steps at 2 ms | same doc, sections 0 and 1d (estimates, not measured) |
| Add Rectangle / Add Polygon | no recorded number in the documents read | `probe-latency.mjs` measures them; the results were not found in the docs |
| Example switch (Demo to Blank load) | 9 to 13.5 s poll; boot Demo load 11 to 15 s; Blank to Demo about 1 s | `DRAW-PLUGIN-END-TO-END/example-load-latency-2026-11-26.md` ("Evidence") |
| Fill colour change | no baseline | new probe |
| Rectangle pointer draw | no baseline | new probe |

## Now (current tree, prototype build)

| Interaction | Median | p90 |
|---|---|---|
| Add Ellipse | not measured | not measured |
| Add Rectangle | not measured | not measured |
| Add Polygon | not measured | not measured |
| Fill colour change | not measured | not measured |
| Rectangle pointer draw | not measured | not measured |

## Expected hotspots (to confirm once measured)

- The pointer draw and ellipse paths mostly depend on `SCENE_BATCH_UNITS` batching, the direct stroke outline (2.89M to 0.65M work units) and the relay batching across crossings. Check the crossing count per frame against the 6 ms frame budget.
- Fill colour change should now rebuild nothing (incremental scene plan). If its latency is still above one or two frames, look at the host cadence, not the geometry.
- The displaced-store retirement, from the Nov 26 doc, is unchanged by today's work and likely still dominates example switches.

## Rerun

Once the scheduler schema mismatch is resolved, run:

`SEMIO_VITE_HMR=0 S_OS_PORT=6064 nohup repo ./📜️script.ts dev playground draw react prototype > <log> 2>&1 &`

The descriptor emitter is now rebuilt and cached, so the next start should skip about 28 minutes. Then run the probe, then stop the server by its PID.

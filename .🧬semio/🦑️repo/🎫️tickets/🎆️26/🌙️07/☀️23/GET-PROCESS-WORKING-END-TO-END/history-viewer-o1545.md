# History S1/S2 and viewer regressions at o1545: transient, not product

Hub o1545 wasm 897be8ee190b vs n0810 9a1955d1. Rerun hs2 (same hub, same scenario, no code change): history 25/25 green, viewer green (reports 🗑️generated/hs2-history-report.json, hs2-viewer-report.json).

## History S1/S2
- o1545 failed only S1 and S2; S3..B3 (including B2/B3, which click step rows and wait for row aria-selected) passed in the same run, so row selection works in the o1545 build.
- S1 ran right after H8 with two `noteShellCommand held process#1's lane for 5000 ms (settling the acknowledged turns)` stalls (16:54:13, 16:54:19). The lane was occupied past S1's 20 s and S2's 30 s waits; S3 at 16:55:03 worked again. Host was heavily loaded (queue depth 13+ on the capacity gate).
- Conclusion: lane-stall timing flake under host load, not a selection-persistence regression. No product or harness change made.
- Residual risk: a >5 s lane hold after Switch Alternative can exceed S1 timeouts; if it recurs on an idle host, make S1 wait for the lane to drain (raise its row wait to 60 s) rather than touch product code.

## Viewer
- The failed import was `.../📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/...` served by vite at 17:02. Every ts/tsx file under that element compiles now (HTTP 200 via vite), and the rerun rendered the viewer with a drawn canvas through V14.
- Conclusion: transient vite invalidation from concurrent edits during the run; no real import error.

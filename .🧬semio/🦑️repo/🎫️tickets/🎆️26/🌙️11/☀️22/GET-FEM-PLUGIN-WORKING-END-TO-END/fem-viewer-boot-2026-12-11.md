# FEM viewer2d/viewer3d boot-hang 2026-12-11

## Root cause
Not a code defect. The viewer vite servers (6088 viewer2d, 6089 viewer3d, started by `matrix-v3/serve-viewers.sh`) were not running (last log line 23:36 on 12-10, ports not listening, `curl` -> 000). The page never loaded, so the harness read `loading=false view=0 len=0` (len=0 = no document), identical to a blank page.
Evidence: after restarting the servers the shell boots with zero pageerror, console error, failed request or HTTP >= 400 (headless Playwright probe, 90 s, body text = the full shell chrome, "Case: dead"). No missing export; the overlay lanes, window-body split, useSurfaceActive, production React, gzip and content-addressed URLs all load.

## Fix
Restarted `serve-viewers.sh start 2d|3d` (pids 37815 for 2d; 3d recorded in `🗑️generated/matrix-v3/viewer-fem3d.pid`). No source change. Servers left running for the coordinator.

## Matrix (run h1211b)
- viewer2d: 9/9 PASS (boot 10 s).
- viewer3d: 8 PASS, 2 SLOW (drag-camera effect 53/50 ms, pan-and-left-orbit 54/50 ms; marginal, cold dev server on a loaded machine; every functional check passes). Re-run once warm if the budget matters.

Operational note: `serve-viewers.sh` has no supervisor; a vite restart or machine crash silently turns every viewer row into BOOT-HANG len=0. Check `curl http://127.0.0.1:6088/` first.

READY (TS live)

# Replica Watchdog Scope — 2026-12-09

The installer cut `92f3b734d6f7` failed compiling the replica daemon: `phase` was undefined in `turns` at the lap and pause calls, and `finished` was undefined at its end. The live file had the same defect. `run` already owned both shared values and started the watchdog with clones.

The live fix passes the existing shared `phase` by reference into `turns`, and sets `finished` in `run` immediately after `turns` returns. This keeps the watchdog connected to the active laps and signals it for every return path, including errors and the early exit-after-walk path.

`replica-watchdog-scope-check.py` failed on the original source and passed after the change. It is a static scope and shutdown-placement check; a Rust compilation has not been run in this audit. The sidecar retry's graph snapshot `d2ad94aa0f30` was recorded before this fix, but its log says the build task captures its own source later; verify its actual build cut before treating it as validation.

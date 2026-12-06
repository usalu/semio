# 🔎️ Serde Core SIGTERM Audit

Read-only audit of the exit 143 (SIGTERM) of the `serde_core v1.0.229` build script during `semio-hub-note-component:component:prototype` on 2026-12-05, 21:40 to 21:52 UTC (22:40 to 22:52 local). Window used for all log filters: 21:40:00Z to 21:55:00Z.

## Verdict

The sender is not identified. Every record that would name one is absent for the window. The warden, a stop request and the reaper are excluded by evidence. Remaining candidates are in-process termination paths and a sibling `cargo:test` in the same lane, neither of which leaves a record. Whether this is expected is undecided; the framework's own note says "sender: unknown" and also calls the Nx exit 130 "no signal", which contradicts the SIGTERM death, so the attribution path is defective.

## Evidence

- Build log `/private/tmp/claude-501/-Users-ueli-Documents-semio/4d57f306-97c4-4893-9e53-966f952c2c99/scratchpad/note-rebuild9.1.txt`, lines 7180 to 7200 and 8392 to 8406:
  - `Compiling serde_core v1.0.229`, then `failed to run custom build command ... (exit status: 143)`.
  - Line 8392: `sender: unknown, no host warden cancel record names this run`.
  - Lines 8398 to 8400: `[cargo:test] still running after 20 s`, and unit-cache waiting on pid 56923 (memchr).
- Lane `/Users/ueli/Documents/semio/.cache/b/r/m/u/l/pc877c8/lane.json`: created 21:20:17Z, last used 21:40:52Z, session `a3fba9d52db0.d`, crate `semio-ui-contract-typegen`. The `t-ce555540` target dir is shared by the cargo test run.
- Warden cancel records `~/Library/Caches/semio/host-capacity/warden/cancelled/`: empty, folder mtime Dec 5 05:31 local. No cancel was written.
- Warden alarms `~/Library/Caches/semio/host-capacity/warden/alarms.jsonl`: 13 entries in the window, all `suspend` (guard) or `resume`. No `cancel`, no `danger` level. Examples: atMs 1796506829334 (21:40:29Z, SIGSTOP of pid 97905), resumes 21:50 to 21:53Z.
- Stop requests `/var/folders/27/msdz25sd5xx04nb0td9hgn0w0000gn/T/semio-repo/501/stop-requests/`: newest entry Dec 3 23:55 local. None in the window.
- Service logs `/var/folders/27/msdz25sd5xx04nb0td9hgn0w0000gn/T/semio-repo/501/`: `exit.log` has no exit or start in the window; `host-*.log` lines carry no timestamps. No line mentions `pc877c8`, `serde_core` or SIGTERM in the window.
- Lease registry `~/Library/Caches/semio/lease-registry/`: no revoke or cancel record found in `history.jsonl` for the window.
- Warden log `~/Library/Caches/semio/host-capacity/warden/warden.log`: 17 `Cannot find module '../📖️process/🟦️.ts'` errors from `🏗️build/🌡️host-capacity/🛡️warden/🔁️loop/🟦️.ts`. Side finding: an import path defect in the warden.

## Candidates

- Host warden: excluded. Its SIGTERM path (`🛡️warden/🔁️loop/🟦️.ts` lines 573 to 575) always writes a cancel record first, and none exists.
- Capacity broker: no revoke record found; not fully verified.
- Reaper: `🪓️termination/🧹️reaper/📜️script.ts` logs kill records, none found for the window.
- Sibling `cargo:test` in lane pc877c8: plausible, not confirmed. No log records its cancel.
- In-process group termination: `🧰️framework/🔨️modules/🏃️process/🪓️termination/🦀️.rs` (lines 98 to 116) sends `kill(-group, TERM)` on a cancel check, an interrupt, or a timeout. `🧰️framework/🔨️modules/🏃️process/🎛️owned-execution/🟦️.ts` (lines 211 to 213) forwards SIGTERM to the group. These leave no record, so they fit the "unknown sender" result.

## Defect Assessment

If the sender is one of the in-process paths, the defect is the missing attribution: `🧰️framework/🔨️modules/🏃️process/🎛️owned-execution/🪦️death-note/🟦️.ts` reports `sender: unknown` and the build tool reports "no signal" for a signal death. The kill decision itself is in `🪓️termination/🦀️.rs` and `🎛️owned-execution/🟦️.ts`. The next step is to find which in-process caller passed a cancel or timeout into that group kill for this run.

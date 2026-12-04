ready to land: /Users/ueli/semio-wave-sp/1204/LC1/stage (queued at the head as LC1, no afters; bases = live, independent of D1)

# LC1 (12/04 21:25): Rust gate no longer depends on the live tree

## Root cause (read from `land-B174648.txt` 28-36, `voids.jsonl`, the door code)
- The gate runs `repo cargo --manifest-path <overlay>` from the LIVE door with cwd = live root. `cargo` is a `root`-mode snapshot command (`snapshot/🔣️.json`), so the repo front door first waits for a healthy live tree, captures a snapshot of the whole live checkout (190-191 k files; `voids.jsonl`: used 189693/189709/191083 per cargo run), runs the tool from that fresh snapshot root, then judges all of those files against the churning live tree. The overlay is only named by an absolute manifest path, so the snapshot of live protects nothing the gate judges.
- Consequences: the verdict `void` ("90 of 190740 files ... changed") is printed by the door every time (3 of 3 cargo ledger rows are void: 74/147/39 files changed), the capture/health wait is the "queued 14+ min" seen by RS23/TC2, and the child boots its tool in a new snapshot root.
- The door's `[repo] still working after N s; last phase started: X` names the last phase STARTED, not the running one. `source.inventory.imports` was only the last phase to begin; it is not proof that the imports projection took 3214 s (its result is memoised; `rememberCapturedV1` computes it inside the capture). I could not measure it: a standalone `captureNxAuthorizerSourcesV1` on the live tree fails here with ENOENT on a mojibake path (`🧰️framework/ð¨ï¸modules`, a latin1-decoded specifier) before the imports phase. Not measured, stated plainly.
- The exit 1 itself is the child's, not the void verdict (the verdict is a notice; the exit code is the child's). The gate's tail kept only the last 4 plain lines, which were all liveness/snapshot notices, so the child's real error was dropped: "named no failing crate".

## Fix (wired in the real call site `rustSpawnV1` / `rustGateV1`)
- `gate.door.snapshot` (policy): the live door's child gets `SEMIO_SOURCE_SNAPSHOT_MODE=off`. No live capture, no health wait, no live-tree verdict: the gate judges the overlay sources by construction; the door is the sealed implementation whose digests were recorded at start (the existing `identity`). The overlay door is untouched.
- `rustDoorMovedV1`: after a failed local group the door identity is re-read; a changed sealed implementation is named as `[door A -> B]` in the fault.
- `rustTailV1`: drops liveness and snapshot notices (`gate.tailNoise`, en + de) and prefixes the stalled phase (`gate.stall`): `[phase source.inventory.imports @3214 s] | repository:command failed with exit code 1 | <real error>`.
- Not done: no change to `source.inventory.imports` itself (no measurement, memo already exists); `repo cargo` outside the gate still snapshots. An open follow-up is to make the door's heartbeat name the running phase.

## Proof (one overlay, nice 15, `BUN_RUNTIME_TRANSPILER_CACHE_PATH=0`, direct bun)
- `rust-change/🧪️tests/🟦️.ts`: 26 pass (3 repeat runs; one earlier run had a flaky pid-liveness check in the pre-existing spawn test, passed 3 of 3 afterwards). New tests: the child sees the switch off for the live door and not for the overlay door (fake `repo` script records its env, the caller's `on` is overridden); tail equals an independent Python reading over four cases including the real B174648 lines (en + de notices); a gate run names phase and moved door in en and de.
- Stage-restricted `tsc` over the gate and its test: 0 errors in the stage files (13 unrelated errors in other live files).
- Precheck `conflicts.py`: `LC1 OK`. Not run: a real `repo cargo` through the gate (hour-long).
- Overlay and scratch deleted.

## Landing notes
- Stage D1 (queued) edits the same gate file (`tee`, first-diagnostic sink) on the same live base; the hunks are disjoint (type lines, the `take` line, the `local(` call line). D1 will need the rebase of the train; if it is refused, restage D1 on top of LC1.
- Files: `rust-change/🚦️gate/🟦️.ts`, `rust-change/🧪️tests/🟦️.ts`, `rust-change/🔣️.json`.

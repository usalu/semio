# Fleet Daemon Restart Check

At 13:39 UTC on December 10, the local repository identity resolved to `g1-m11`, which appears in the coordinator’s old-stage group. The live fleet query reported a stale readiness heartbeat at `repo-mcp` stage 2 of 5, attempt 175. The machine heartbeat was 28 seconds old and the readiness record was 11.3 hours old. The local daemon lock identified PID `31045`, and the read-only process check confirmed it was alive. The side task checked the machine and did not restart its daemon. The XLSX browser build and native tests continued.

## Follow-up at 16:23 UTC

The fleet still showed g1-m11 at attempt 175 and stage 2 of 5 (repo-mcp). Its readiness record was 14.1 hours old while the machine heartbeat was five seconds old. The local daemon lock still names PID 31045, and a signal-0 check confirmed the process was alive. The restart remained pending at that check.

## 17:20 UTC verification

Local enrollment and the daemon lock both report `g1-m11`. PID `31045` was alive. Fleet status reported stale readiness at `repo-mcp` (2/5), attempt 175, with a 15.0-hour-old readiness record and a 14-second-old machine heartbeat. The daemon was left running during the check.

## 18:20 UTC verification

The local enrollment still reports `g1-m11`. The same daemon PID, `31045`, remains alive, and the check left it running. The fleet record was still at `repo-mcp` 2/5, attempt 175, at 18:03 UTC. The targeted fleet query at 18:20 could not refresh the remote record because the fleet, workers, and rates readers failed to finish.

## 18:57 UTC fleet verification

The worker inventory still showed `g1-m11` at `repo-mcp` 2/5 with a 59,830-second-old readiness record. The Linux worker `g1-m04` and Windows worker `g1-m05` were both offline. The local Docker command is unavailable, so the checkout cannot start a Linux container here for an independent run. The available local Rust targets are macOS and WebAssembly.

## 19:07 UTC verification

The local daemon lock still identifies `g1-m11` and PID `31045` was alive. The targeted fleet query classified the worker as offline with a 1,141-second-old machine heartbeat. Upgrade readiness remained at `repo-mcp` stage 2 of 5, attempt 175, with a 60,464-second-old record. The daemon remained running and the local XLSX prototype build continued.

## December 11 verification

The 01:32 UTC fleet snapshot reported this Mac as `g1-m11`, offline at `repo-mcp` 2/5, attempt 175. Its readiness record was 83,524 seconds old and its last machine heartbeat was 24,201 seconds old. PID `31045` was still alive. The single-machine status check did not restart it. Linux and Windows fallback requests both reached fleet candidate selection and found no ready checkout. Native local checks continued.

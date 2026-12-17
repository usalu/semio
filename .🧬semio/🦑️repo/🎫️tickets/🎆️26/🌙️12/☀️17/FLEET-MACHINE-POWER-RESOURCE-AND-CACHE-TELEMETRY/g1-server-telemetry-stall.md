# g1-server telemetry stall (memory.json and metric rings)

## Writer
- `memory.json` is written by the `ready` role (`createReadyMemoryMirrorV1`, sidecar/ready/🟦️.ts), hosted inside the `build-agent` sidecar process. The rings are written by the same sidecar family (metrics collector).
- The `pid` field in memory.json (67036) is the host-capacity warden. It was alive and healthy throughout (state.json fresh, alarms current). It only produces the state that `ready` mirrors.

## Cause
- 12:34 local (11:34Z): the `ready` role restarted on a sidecar code-change event while another developer's refactor of `process/artifacts/native-build/storage` was half-applied.
- The role then crash-looped on import errors, retrying every 300 s: first `withFixedFundedMountedParentV1` not found in `storage/fixed`, later `requireNativeImageCensusV1` not found in `storage/image/detach`. About 30 consecutive failures.
- The `build-agent` process (pid 61722) stayed up and reported `running`, so no process looked dead. The sidecar-crashes.json file shows health/agent/cache loops failing with the same refusal.
- Other origins were unaffected because they did not load the tree during this window.

## Action
- No restart was needed. A fresh bun import of the ready entry succeeded at 15:10 once the concurrent edit landed the missing exports. The next role retry (about 15:11) loaded it.
- No code change, no launchctl, no supervisor restart.

## Verification
- 15:12:00 onward: memory.json mtime advances every ~10 s and t0.ring every ~10 s (checked for 70 s, 15:12:19 to 15:13:19).

## Follow-up risk
- The telemetry mirror shares an import graph with native-build storage, so any half-applied edit there silences telemetry for the whole fleet node. Consider isolating the mirror, or keeping the last good module, as a separate ticket.

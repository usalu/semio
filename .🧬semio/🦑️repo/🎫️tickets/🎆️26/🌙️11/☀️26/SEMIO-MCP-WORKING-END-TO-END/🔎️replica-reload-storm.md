# Replica reload storm: why the daemon reloaded every few minutes and rescanned the tree each time

## Verdict

Three defects multiplied each other. 86 graceful reloads, each creating about 30 new FSEvents streams (one per top-level directory), a 618k file scan and a 205k entry publish, is what fed `fseventsd` (17 GB RSS on this 16 GB host).

1. **Reload trigger without coalescing.** `createAttesterV1` (`🩺️attest/🟦️.ts`) hashes the code closure on every heartbeat: every `🟦️.ts` and `📜️script.ts` below `🤝️shared-worktree/` (the whole module, not only `🔁️replica`; tests excluded) plus every file they import through relative specifiers (JSON schemas, text catalogues, shared libraries outside the module). The run command passes no policy, so the defaults applied: the closure must be stable for **5 s**, the process must have run **30 s**, the jitter is 0 to 60 s. With 50+ machines editing the live worktree this closure changes many times an hour, and every pause longer than 5 s ended in a reload. The daemon returns from `runV1` with `restarting`, the supervisor (`🛟️supervisor`, `child()`) sees the exit code 0 plus `reload` and the launchd job restarts `boot.sh`.
2. **A store that answers late at start forces a full tree walk.** In every log the sequence `store-unreachable (stalled)` then `store-reachable` follows `started` within seconds (the first probe of the store guard on a loaded NFS mount). `runV1` treated any recovery as an outage: `full=true; nextWalk=0`, which is the 617,879 file `scan`.
3. **The known directories were never saved.** The directory table (`dirs.*` parts) lives only in checkpoints, never in the log. A graceful stop appended the log delta but wrote no checkpoint, so the checkpoint on disk (here 235 MB from 13:48, generation 208) carried directory mtimes that were up to 20 minutes old. After a start the directory sweep found every directory that moved since and re-listed all of them (`.git/objects/xx`, tickets, `.cache`-adjacent trees): that is the 60k to 600k entry `publish` progress lines after a start (observed totals per start between 0 and 617k, rising with the tree size). Probe on the live checkpoint: 617,756 files, 0 racy, 98.7 % of a 15k sample unchanged, so the file state itself was fine; only the directory table was stale.

The restart itself does close the FSEvents watches: `watcher?.close()` in the `finally` of `runV1` closes every handle of the set (`🌳️roots` `close()`), and the pending-add race is guarded by `closed`. The streams per restart are therefore a symptom of the reload rate, not a leak. The fix reduces the number of restarts, and `watcher` is now also cleared before the long state close.

## Fix

Policy (`🗺️topology/🔣️.json`, schema `Reload`, type `FleetTopologyV1.replica.reload`):

```
"reload": {"quietSeconds": 300, "minimumIntervalSeconds": 1800, "maximumDeferSeconds": 3600, "jitterSeconds": 60, "fullWalkAfterGapSeconds": 900}
```

* `quietSeconds`: the closure must have been unchanged for 5 minutes (was 5 s). Every change restarts the timer.
* `maximumDeferSeconds`: a closure that is never quiet is still adopted once it has differed for 60 minutes since the first difference (new `deferLimitMilliseconds` of the attester; `adopt.first`), so a busy fleet cannot hold back code forever.
* `minimumIntervalSeconds`: at least 30 minutes between reloads (was 30 s), enforced as the minimum uptime of the process.
* `jitterSeconds`: unchanged 60 s spread per origin.
* `fullWalkAfterGapSeconds`: a full tree walk after a start or a store recovery only when the directory table is empty or the gap (time since the state was last written at start, length of the outage after a recovery) reached 15 minutes. Shorter gaps are reconciled from the saved state by the hint, hot, directory and file tiers; the scheduled walk (`walkSeconds`, 30 min) still runs.

Code:

* `🩺️attest/🟦️.ts`: `deferLimitMilliseconds`, `adopt.first`, `quietAt = min(since + stable, first + deferLimit)`; the jitter is added to `quietAt`.
* `🔁️replica/🟦️.ts`: `restartDeferLimitMilliseconds`, `fullWalkAfterGapMilliseconds`; `stateIdleMillisecondsV1`, `fullWalkDueV1`; `outageSince`; the initial `nextWalk` and the store recovery use `fullWalkDueV1`; `closeReplicaV1(replica,{checkpoint})` and `runV1` writes a checkpoint at every orderly end, so the next start resumes with current file and directory tables (only what changed during the downtime is reconciled).
* `🔁️replica/⌨️command/🟦️.ts`: passes the policy as options (`restartStableMilliseconds`, `minimumUptimeMilliseconds`, `restartDeferLimitMilliseconds`, `restartJitterMilliseconds`, `fullWalkAfterGapMilliseconds`).
* Policy, schema, type, Python validator and fixture of `🗺️topology`.

## Tests

* `🩺️attest/🧪️tests/🕰️reload-coalescing/🔣️.json` (language-agnostic timeline cases: policy, edit times, expected reload second) and `🩺️attest/🧪️tests/🐍️reload.py` (independent model). `🩺️attest/🧪️tests/🟦️.ts`: the real attester reproduces every case (75, 155, 215, 300, 425 s, never), the Python model agrees, a burst that ends is adopted when quiet, `fullWalkDueV1`, `stateIdleMillisecondsV1`, and a daemon restart from a persisted state does not walk the whole tree (0 scans) while `fullWalkAfterGapMilliseconds:0` does.
* `🗺️topology/🧪️tests` (TS and Python fixture, with four new invalid-policy cases): 75 pass.
* `🔁️replica/🧪️tests/🟦️.ts`: 70 pass. `🩺️attest` file: all 49 static tests pass when run one at a time; the whole file and the file `🛡️resilience.ts` are killed from outside (exit 137/143) on this memory starved host (the test `the real self-check command passes on the real module` spawns a full module load; the same self-check run by hand prints `ok: true`, 52 modules). `🛟️boot.ts` has one failure unrelated to this change (the macOS `sample` stack of a blocked loop).

## Effect

Measured 14:20 to 14:51 (sampler `🗑️generated/reload-samples.txt`, one line per minute):

* Reloads: 1 in 30 minutes (86 to 87, at about 14:50; the previous rate was one every few minutes, 86 in total). That one reload moved the daemon from the old code onto the new code, so it was still ended by the old code, which writes no checkpoint: the new process therefore started from the stale directory table and again published 617,877 entries. This is the last storm; the next reload is ended by the new code (checkpoint at stop, 5 min quiet, 30 min minimum, no forced walk).
* `fseventsd`: 17 GB RSS throughout; compressed 15 GB falling to 11 to 14 GB. It does not shrink by itself, only stops growing (no new reload clients). `sudo killall fseventsd` (user action) resets it.
* Still to verify at the next reload (not yet happened at report time): zero `scan` events and a small `publish` total after the start.

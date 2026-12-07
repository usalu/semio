# Snapshot Reuse for Retries of Frozen Runs (2026-12-05)

## Problem

`repo run <task> --source=snapshot` captured the live tree again on every invocation. With 50+ machines editing, every retry of a multi-hour release (for example after a SIGKILL on a 16 GB worker) got a new digest, so unit keys changed upstream-first and nearly everything recompiled (3,800 units, then 1 reused).

## Answer: do the repo's own automatic restarts keep the snapshot?

From the code:

- Restart supervisor (`🧷️format-stamps/🔄️reexec/🟨️.mjs`, `runWithStaleReexecV1`, text `Restarting with the current implementation (n of 6)`, edit variant `... restarting with a fresh snapshot`): it relaunches `execPath + argv + environment` of the process that failed. It wraps only `runBuildCliV1` (`🚪️door/🔄️restart`), never the snapshot hook of the front door (`🚪️door/🏃️main`, `snapshotDoorV1` runs before it and outside it).
- In a `--source=snapshot` run the process under the supervisor is the frozen child (checkout = lane, `SEMIO_SOURCE_SNAPSHOT*` in its environment, lane lease held by the front door for the child's whole life). Its restarts relaunch inside the same snapshot: the snapshot digest and the lane are kept. "Fresh snapshot" in the edit message names a fresh observation inside the child, not a new capture of the live tree.
- The front door itself has no restart loop. A new capture happens only when the whole `repo` process is started again (a retry after exit 75 exhaustion, SIGKILL, a human or a loop). It re-enters `snapshotDoorV1` -> `snapshotRunV1` -> `snapshotAcquireV1`, which refreshes the same lane (incremental, same lane name when free) to the current live tree, so the digest changes. That is what broke the retries.
- `digest` mode runs (live execution) do restart through the supervisor and re-enter the door: they recapture. Frozen release tasks are not affected.

So no change to the supervisor was needed; the gap was the fresh invocation.

## Design

1. Schema first: the catalogue flag `--snapshot=<last|digest>` (operation `run`, en+de help, example) in `⚙️operations/🔣️catalog.json`; help fixture extended; policy `environment.reuse` = `SEMIO_SOURCE_SNAPSHOT_REUSE` in `📸️snapshot/🔣️.json` and its schema; messages `pin.*` in `📸️snapshot/📖️texts/🔣️.json` (en+de).
2. Recording: every root-mode capture of a snapshot task records `{task, roots, digest, lane}` atomically in `<snapshot base>/.reuse/<key>.json`, `key = sha256(JSON [task, roots])[0:16]` (`📸️snapshot/🔁️reuse/🟦️.ts`). One record per task and roots on one checkout; notice `pin.recorded` prints the full digest.
3. Option: `--snapshot=last` or `--snapshot=sha256:<64 hex>` is taken out of the arguments by the door (`🎯️source/🟦️.ts`, `takeSnapshotSourceOptionV1`) with `--source`; invalid or disagreeing values are refused in both languages (exit 2). Without a snapshot task (`--source=live`, no `executionSource`) it is refused (`pin.needs`).
4. Validation (`snapshotReuseTakeV1`): record exists (`none`); the pin equals the recorded digest (`other`); the lane lease is free and taken again for the whole run (`busy`); the lane receipt and the digest sealed over the lane manifest both equal the recorded digest, receipt consistent, same mode, folder present (`moved`: recaptured by another command, retired by the pruner or changed). The lane is not touched and `snapshotAcquireV1` is skipped, so nothing is copied and the digest is unchanged.
5. Typed pin that fails: `SnapshotRefusalV1`, message in en+de (`pin.refused` + reason), exit 2, nothing starts, never a live fallback. Pin from `SEMIO_SOURCE_SNAPSHOT_REUSE=last` (automatic, for wrappers): the same check, but on failure the notice `pin.recapture` names the reason and a new snapshot is captured (a code change that retired the lane recaptures; an environmental retry reuses).
6. Code-change restarts: unchanged. Starting without `--snapshot` and without the variable recaptures and re-records.

## Files

- `📸️snapshot/🔁️reuse/🟦️.ts` (new): key, record, `snapshotReuseTakeV1`, refusal text.
- `📸️snapshot/🟦️.ts`: `retain` in `snapshotRunV1`, reuse before taking a lane, record after capture.
- `📸️snapshot/🚪️door/🟦️.ts`: retain request, `pin` port, refusals answered with exit 2 (also for the existing source refusals), `SEMIO_SOURCE_SNAPSHOT_REUSE`.
- `📸️snapshot/🎯️source/🟦️.ts`: `SnapshotRefusalV1`, `snapshotPinV1`, `--snapshot` parsing.
- `🚪️door/🏃️main/🟦️.ts`: passes the pin.
- Tests: `🎯️source/🧪️tests/{🟦️.ts,🔣️.json,🐍️.py}` (options fixture with Python `argparse` oracle, key oracle `hashlib`, door routing) and `🔁️reuse/🧪️tests/🟦️.ts` (lease and digest validation, run-level record, reuse without capture, typed refusal, automatic recapture). Both pass with plain `bun test` (the `repo` launcher refused here with `exact managed workspace Source binding required`, an environment state unrelated to this change); `tsc` shows no errors in the touched files. The door tests got an explicit `admit` port because the real capacity queue hangs while a release runs.

## Command for the release retry loop

First attempt (records the snapshot) and every retry (reuses it):

```
repo run @semio-tech/semio-tech-play:build --configuration=release --source=snapshot --snapshot=last
```

The first attempt of a new release has nothing recorded: run it once without `--snapshot` (the declared `executionSource` already implies the snapshot):

```
repo run @semio-tech/semio-tech-play:build --configuration=release
```

Loop shape:

```
repo run @semio-tech/semio-tech-play:build --configuration=release || until repo run @semio-tech/semio-tech-play:build --configuration=release --snapshot=last; do [ $? -eq 2 ] && break; sleep 30; done
```

Exit 2 means the snapshot cannot be reused (lane busy, retired or recaptured): read the message, decide to start a new release attempt without `--snapshot`. For `release-verify` and `release-export` the same flag applies per task; each task has its own record. Alternatively `export SEMIO_SOURCE_SNAPSHOT_REUSE=last` once for the loop: it reuses when possible and recaptures with a notice otherwise.

Caveats: the retry runs the code of the first capture (by design, the release is frozen); a lane idle for 24 h or under disk pressure is retired by the pruner and then the retry is refused or recaptured.

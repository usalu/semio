# Snapshot missing-module retry

Incident: catalog run 18 froze a snapshot holding `🌡️host-capacity/🎫️gate/🟦️.ts`, which imports `../🛤️lanes/🚪️admission/🟦️.ts`; a peer landed that file seconds later. The slice worker exited 75 ("Cannot find module") three times against the same frozen folder and the run failed.

## Cause

- `repo run` is a `digest` mode snapshot command: it runs on the live tree, the graph read is bound to the held snapshot folder (`📸️snapshot/📌️read`), the worker reads project source from it.
- `👷️slice-pool` only recognised `Private Nx engine import missing: ...`; a Bun `Cannot find module '<spec>' from '<importer>'` counted as an ordinary same-cause failure (3 identical, then `host-slice-worker-failing`). Restarting on the same snapshot can never help.

## Change

1. `🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🔕️quiet`: `missingModuleOfV1` (loader message, relative or absolute specifier, absolute importer) and `missingUnderV1` (the same missing import seen on the live tree through the snapshot folder).
2. Slice pool: a module missing below the snapshot folder is waited for on the live tree (existing settle/quiet logic, unchanged bounds). Landed or importer gone: typed `slice-snapshot-stale` (no worker restart). Still missing after settle: `slice-import-missing` naming the importer and missing path of the checkout (never snapshot paths). Live-tree reads also recognise the loader message now (no more 3x failure).
3. Service: refusal code `snapshot-stale` (schema `RefusalCode`, optional `Refused.fields`), texts `host-slice-snapshot-stale`, en/de.
4. Client `requestPlanV1`: on `snapshot-stale` it runs `refreshStaleSnapshotV1`: en/de progress line naming importer and module (`host-snapshot-refreshing`, update i of 3), settle `2 s * i` (cancellable), update, `host-snapshot-refreshed`, then reads again with the new digest. Bounded by `SNAPSHOT_REFRESH_V1.maximum = 3`; afterwards the refusal itself is thrown.
5. Snapshot: `snapshotRunV1` (digest mode) registers a refresher (`snapshotRefresherSetV1` / `snapshotRefreshV1` in `📌️read`): incremental `snapshotAcquireV1` into the same held lane, rewrites receipt, manifest, env digest, restarts the verdict watch (`snapshotWatchV1.discard`). `acquire` hoisted so capture and update share one call.

The run's own implementation (`Private Nx engine import missing`) keeps its existing wait path.

## Tests

`🏡️resident/🧪️tests/🪞️snapshot-missing-module` (fixture `🔣️.json`, Python oracle `🐍️.py`): parser equality, path mapping, three pool scenarios (already landed, lands during wait, never lands), client refresh (en/de, growing settle, no refresher, cancel), refresher registry.

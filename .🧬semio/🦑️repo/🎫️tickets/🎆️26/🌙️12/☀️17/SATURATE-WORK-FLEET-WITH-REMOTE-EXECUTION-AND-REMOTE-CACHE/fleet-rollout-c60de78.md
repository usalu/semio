# Fleet Rollout of the Offload Fixes (sealed c60de78efa27, 2026-12-18 ~15:10 to 15:25 CET)

## What was delivered and how

- `c60de78efa27` is the digest of the sealed tooling entry (`🏛️sealed/🚪️entry`) on g1-server. It is not a mesh-adoptable store key: `repo fleet mesh call <origin> adopt <digest>` needs a full 64-hex digest under `<store>/v1/bootstrap/code/`. The newest bootstrap code snapshot is `7f8320b560578761f027eec700310efc5c7d4aadab6afc2c2e8f7ee5b8736a1b` (4074 files, created 14:46). I checked it carries the changes (`maximumPreparing: 64`, `unknownMegabytes: 768`, `OFFLOAD_PREPARATION_FULL_V1`, `fleetIdleMemoV1`, `writeUnitCostV1`, `outranksLine`), so that is what was adopted.
- Workers report `boot.state.source: worktree` and no code digest through the mesh `status` verb; the only digest visible per worker in the scheduler is `semio-command-node`, unchanged (`ba707358...` on 13 darwin workers, `883fe1b8` g1-server, `d1de76d8` g1-m04). Per-worker sealed implementation is promoted by each worker itself (collect class `implementation` says "the sealed snapshot it runs now"), so what I could deliver centrally is the replica boot code snapshot plus a replica restart.
- `adopt` (18 workers in parallel, m01 m03 m04 m05 m06 m07 m08 m10 m11 m12 m13 m14 m15 m16 m17 m18 m20 m21): all `ok`, 4074 files unpacked to `<entry>/code/7f8320b5...` (m05 under `C:\Users\Ueli\AppData\Local\semio\fleet\entry\code`, m04 under `/home/deck/.local/share/semio/fleet/entry/code`). Install answer `current` (bootVersion 48), so adopt alone restarted nothing.
- `restart-replica` (same 18): all `ok`; pids changed on 17, m05 kept pid 40832 (Windows, daemon `starting` afterwards).
- g1-m02 answered `status` with a mesh error (not reachable as a worker), g1-m09 never enrolled, g1-m19 not in the roster: not touched.

## Scheduler (g1-server, gRPC :8980, worker API :8981)

- Sidecar mechanism: launcher `build-scheduler` (pid 55561, `.cache/f/sidecars/build-scheduler.json`) supervises the role child (`code-scheduler.json`, pid 55650, `current:false`, stale since 12:40Z). Its own-code restart rule (2 min quiet / 9 min max) never fired because the tree is edited continuously, and the zero-gap hand-over is only triggered by that closure watch (no signal or CLI trigger exists).
- I sent SIGTERM to the child only (launcher kept). The launcher restarted it after its crash-ladder delay (15 s): `14:15:09Z serving http://192.168.178.70:8980, worker api :8981`, `code-scheduler.json` now `pid 15379, current:true, running == disk digest 4ba4cbc50eb1`. It runs the code with `maximumPreparing: 64`.
- Gap was about 15 s (not zero); workers re-registered on their own (journal restored: 0 queued/executing lost by design of the journal, the restore line said `restored 5` earlier). 15 workers registered again within about 60 s (all that were registered before). `repo remote-execution status`: `grpc.probe.reachable true`, started `2026-12-18T14:15:09Z`.

## Per-worker before and after

Before = `fleet status --section=hosts` at 15:06; after = 15:20. Cores / available GB / total GB / watts. Registered = scheduler worker row (concurrency / running / headroom) and its `semio-command-node`.

| origin | state before (host/exec) | cores / free / total / power before | state after | cores / free / total / power after | scheduler worker after | command node |
|---|---|---|---|---|---|---|
| g1-m01 | free/idle | 12 / 7.4 / 16 GB / 7.1 W | free/idle | 12 / 8.7 / 16 GB / 5.2 W | 12c/1run/headroom | ba707358 |
| g1-m02 | offline/- | 10 / 7.2 / 16 GB / 18.2 W | offline/- | 10 / 7.2 / 16 GB / 18.2 W | not registered |  |
| g1-m03 | busy/refusing | 10 / 3.4 / 16 GB / 23 W | free/busy | 10 / 6.8 / 16 GB / 18.5 W | 10c/1run/headroom | ba707358 |
| g1-m04 | busy/refusing | 12 / 11.6 / 15 GB / None W | busy/refusing | 12 / 10.8 / 15 GB / None W | 12c/0run/no headroom | d1de76d8 |
| g1-m05 | offline/- | 16 / 21.9 / 64 GB / 103.7 W | stale/- | 16 / 40.4 / 64 GB / 101.5 W | not registered |  |
| g1-m06 | free/- | 10 / 8.0 / 16 GB / 1.4 W | free/- | 10 / 8.3 / 16 GB / 8.3 W | not registered |  |
| g1-m07 | free/busy | 10 / 8.6 / 16 GB / 18.8 W | free/busy | 10 / 8.9 / 16 GB / 11.6 W | 10c/2run/headroom | ba707358 |
| g1-m08 | busy/absent | 10 / 3.9 / 16 GB / 12.6 W | busy/absent | 10 / 3.4 / 16 GB / 3.3 W | not registered |  |
| g1-m09 | unknown/- | - / - / - GB / None W | unknown/- | - / - / - GB / None W | not registered |  |
| g1-m10 | free/idle | 10 / 7.0 / 16 GB / 11.5 W | free/busy | 10 / 8.2 / 16 GB / 10.4 W | 10c/1run/headroom | ba707358 |
| g1-m11 | free/busy | 10 / 8.9 / 16 GB / 6.3 W | free/idle | 10 / 9.6 / 16 GB / 22 W | 10c/1run/headroom | ba707358 |
| g1-m12 | free/idle | 10 / 7.6 / 16 GB / 10.5 W | free/busy | 10 / 8.4 / 16 GB / 11.8 W | 10c/1run/headroom | ba707358 |
| g1-m13 | busy/idle | 10 / 4.5 / 16 GB / 4.8 W | busy/refusing | 10 / 4.2 / 16 GB / 1.4 W | 10c/0run/no headroom | ba707358 |
| g1-m14 | free/idle | 10 / 7.1 / 16 GB / 10.2 W | busy/refusing | 10 / 7.4 / 16 GB / 3.2 W | 10c/0run/no headroom | ba707358 |
| g1-m15 | free/idle | 10 / 8.3 / 16 GB / 10.6 W | free/idle | 10 / 7.1 / 16 GB / 1.9 W | 10c/0run/headroom | ba707358 |
| g1-m16 | busy/refusing | 10 / 4.3 / 16 GB / 3.5 W | busy/refusing | 10 / 4.3 / 16 GB / 3.8 W | 10c/0run/no headroom | ba707358 |
| g1-m17 | free/idle | 10 / 7.0 / 16 GB / 2.3 W | free/busy | 10 / 7.4 / 16 GB / 6 W | 10c/1run/headroom | ba707358 |
| g1-m18 | free/idle | 10 / 7.2 / 16 GB / 11.7 W | free/busy | 10 / 8.1 / 16 GB / 16 W | 10c/1run/headroom | ba707358 |
| g1-m19 | offline/- | - / 7.7 / 16 GB / None W | offline/- | - / 7.7 / 16 GB / None W | not registered |  |
| g1-m20 | free/busy | 10 / 7.0 / 16 GB / 4.3 W | free/busy | 10 / 7.0 / 16 GB / 2.9 W | 10c/1run/headroom | ba707358 |
| g1-m21 | offline/- | - / 8.6 / 16 GB / None W | offline/- | - / 8.6 / 16 GB / None W | not registered |  |
| g1-server | busy/idle | 10 / 14.4 / 32 GB / 37.4 W | busy/idle | 10 / 14.4 / 32 GB / 39.2 W | 8c/0run/headroom | 883fe1b8 |

Workers registered before: 15 (m01 m03 m04 m07 m10 m11 m12 m13 m14 m15 m16 m17 m18 m20 and g1-server); after the scheduler restart: the same 15. m06 and m08 are not registered although the host is up (no worker sidecar), m02, m05, m21, m19 offline, m09 never enrolled.

## Retired, disk-blocked and other workers

| origin | finding | action |
|---|---|---|
| g1-m05 | retired by g1-m12 (probation put differs, no `autoLift`, old-code record); host reachable, adopt and restart-replica ok, daemon `starting` | lifted: `bun .../🔁️replica/📜️script.ts retire g1-m05 --undo --worktree <root> --store /Users/Shared/semio-store --language en` (installed `repo replica` does not know `retire`); `retired.json` now `retired:false`, probation until 15:57. Watch whether it attests and registers. |
| g1-m06 | not retired any more (record `retired:false`); readiness record expired, up but no worker sidecar registered | nothing to lift; adopt and restart-replica done |
| g1-m19 | retired (stale-base-write, 2026-12-11), not in the mesh roster, offline 9.7 days | not lifted: unreachable, an old publisher would republish stale content; needs operator enrolment |
| g1-m09 | never enrolled (mesh `never-enrolled`) | operator |
| g1-m04 (Linux) | launcher refusal `disk-unfit`: 0.72 GB free of 499 GB; largest `cache/t` 132 GB; `fleet collect` (all routine classes and `repository-partitions`) freed 32 MiB only, the rest is held by the checkout/store | not fixable through the closed mesh verb set (no delete verb); the operator must free `cache/t` on the machine |
| g1-m12 | `rust` cache image needs 24 640 MiB, 12.4 GiB free; largest `root/.git` 21 GB, images 8.6 GB | `fleet collect` classes (unit-cache, content-store, ticket-output, overlays, leaked-images, cache-images, build-outputs, implementation, repository-partitions) freed 0 B (`cache-images` refused: exit 1); not fixable remotely |
| g1-m02, g1-m21 | offline workers (mesh reach ok, status call fails for m02; m21 adopt and restart ok) | no worker registered yet |

## Verification

- `repo remote-execution status`: scheduler up since 14:15:09Z, probe 52 ms, 15 workers with concurrency 8 to 12, 0 executing/queued at that instant.
- Not verified: that the live scheduler reports the new `maximumPreparing` (the status output has no policy field; the value is read at startup from `🏗️build/🔣️policy.json`, which contains 64, and the process started after its edit) and that workers' own sealed implementation became `c60de78efa27` (workers still list `semio-command-node ba707358`; each worker's setup stages are failing for unrelated reasons, see `repo fleet why-not-ready`: install compile errors on m03/m14/m15/m20, APFS commitments on m10/m11/m18, memory guard m08/m13/m16).

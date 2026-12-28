# 🧭️ First obstacle of every worker, 27 December 2026, 04:45 to 05:15 CET

Sources: readiness, attestation and sidecar records in the fleet store, and the mesh verbs `ping`, `status`, `log`, `service` (read-only). Nothing was restarted, collected, resynced or switched. Scripts: `ready-matrix.py`, `ready-tails.py`, `worker-facts.py`.

18 of 20 machines answer the mesh. The scheduler listed 13 workers at 04:44 and 15 at about 05:00.

## What was wrong in yesterday's picture

- **Every `native` fault text is 107 to 120 hours old** (m02, m08, m10, m14, m16, m18, m20, m22). The stage has been held since 22 December and never ran again. None of these texts describes today: not `mod active`, `peaks`, `readiness::unanswered`, the catalogue difference, the custody crate or the promotion failure.
- **"Planning-snapshot drift" is not a cause.** The sentence is an information notice that is printed last. The real causes above it differ: m07 cannot load a source of the project graph (`…/wgpu/⌨️native-entrypoint/🟦️.ts`), m21 `plan-grant-unfundable` (no memory for the plan), m15 cancelled again and again by interactive work (one run: 23,170 s, ended by the memory warden).
- **m03, m06, m10: the sync is on and the readiness loops live** (records 0 to 5 minutes old). m03 and m10 published within their recent samples.
- **m05 is back on the network** (Windows).
- **m12 is not a broken boot.** Its sync was switched off on purpose about 02:15 UTC today, and g1-m03 sent it a `rebaseline` at 03:20 UTC. Somebody is working on it. While the sync is off, its replica service starts no build agent.
- `attest.json` `sync: false` does not mean "switched off"; it is also false while a machine lags or rebaselines.
- Host names (corrected 05:58): the full names differ, but m02, m07, m20 and m15, m18 share the same name except for the number macOS appends, so the finding of the fleet status still holds.

## Per worker

"Registered" is the scheduler's list at about 05:00. "After batch 7" is a prediction from reading `common-batch-7-stage`, not a measurement.

| Worker | Registered | First obstacle today | After batch 7 |
|---|---|---|---|
| m01 | yes | `SEMIO_READY=off` (user's switch); its record is 240 h old | no change |
| m02 | yes | none, ready | no change |
| m03 | yes | `dependencies` waits: 201 replica events to apply, 3,283 files missing; and `native` is held | starts `dependencies` once caught up |
| m04 | no | on, but refuses the login; its replica service is silent since 25 December | no change |
| m05 | no | sync off on purpose for 4.4 days; replica runs an older sealed version because `sealedFileV1` was missing at its last start (not found in the live file either) | no change |
| m06 | yes | ready; disk 6 to 7 GiB free, 3,318 files missing | no change |
| m07 | yes | withholds `cargo` and `run`: `workspace` failed on the graph source above, later stopped while waiting for memory | no change; needs `ready-true-cause-stage` |
| m08 | yes | `dependencies` waits: 253 replica events; `native` is held | starts `dependencies` once caught up |
| m09 | no | never enrolled | no change |
| m10 | yes | `dependencies` waits: 18 replica events; `native` is held | starts `dependencies` |
| m11 | yes | none, ready; memory tight | no change |
| m12 | no | sync paused, in repair (see above); 28,142 files missing | no change |
| m13 | no | off the network (neither .140 nor .184 answers) | no change |
| m14 | listed as `absent` | `dependencies` needs a launch proof of the held `native`; so the cache image of the worker home is never attached and no TypeScript is installed | **the clearest gain**: `dependencies` may start |
| m15 | yes | ready; disk 10 GiB free, below its 12 GiB reserve, collectors free nothing | no change |
| m16 | yes | ready; the disk refusal of the dependency image is 107 h old. 19 GiB are free, the image asked for 27.2 GiB, so it would probably fail again | may run into the disk refusal |
| m17 | yes | `native` itself is held and nothing behind it may start; no TypeScript installed | `dependencies` may start |
| m18 | yes | none, ready | no change |
| m19 | no | retired | no change |
| m20 | no | `dependencies` was running at 04:57 (waited for memory before) | same rule as m14 |
| m21 | yes | ready; `workspace` cannot get its memory | no change; needs `ready-true-cause-stage` |
| m22 | yes | incomplete tree: 15,136 of 436,239 files missing, so each start stops on another missing module. It is catching up (about 4,300 files between two readings, a few minutes apart); the loop started again at 04:01 UTC | `dependencies` may start after that |

Ready by their own record at 05:00: m02, m06, m07 (without `cargo`, `run`), m11, m15, m16, m18, m21.

## Open findings for other areas

- m22: the installed gate is put back every one to two minutes ("differed from the sealed one"). Two writers seem to disagree. Not examined.
- m08: ten remote compile units ended `failed 14` between 03:48 and 03:51 UTC, later ones completed. For `remote-cache-exec`.
- Half-arrived changes stop loops: `received-pool.ts` was missing at 03:45 UTC on m14 and m16. For `change-sets`.
- The readiness loop stalls for 2 to 19 s at a time on most workers.

## In work

- `ready-true-cause-stage`: true cause of a stage run; a starved `workspace` run is no failure, withholds nothing and is ended after a bound.
- `why-not-ready-present-stage`: `repo fleet why-not-ready` names the present obstacle and the age of what it quotes.
- Audit of all open blockers (`blockers-audit.md`).

## Not checked

- Whether the dependency image exists on m16 today. m21's `workspace` after 03:40 UTC. Cargo was not run anywhere.
- m16 runs another replica engine (`48ceffa6a7d8`) than the others (`e13d499a7060`); reason unknown.

## Added at 06:10: the `dependencies` partition

- It exists in two kinds: a cache image or a plain folder. A machine keeps the kind it has; only a machine that starts from scratch, or after a reset of this partition, gets the image by default on macOS and needs 27.9 GB free (lean-builds, read in the code). **Do not reset `dependencies` on a machine with less space.**
- Image seen: m08, m17, m18, m21, m22. No image but content, so probably the folder kind (inferred): m02, m03, m06, m07, m10, m11, m15, m16, m20. m14: neither.
- **Correction for m16 after batch 7:** the old failure text still counts as a need of 27,890 MiB in the disk check of every stage (`🚦️ready/🟦️.ts`, line 2443 in `b7-source-stage`), so `dependencies` would be refused there although no image is needed. Fix planned: the need counts only for the stage that failed and only while the failure applies to the present inputs.

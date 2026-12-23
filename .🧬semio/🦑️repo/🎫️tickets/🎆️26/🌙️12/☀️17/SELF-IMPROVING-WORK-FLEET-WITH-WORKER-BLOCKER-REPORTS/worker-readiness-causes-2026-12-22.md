# Worker readiness: cause, owner and next step per machine

State of 2026-12-22, 17:50. Sources: fleet store, gate reads, blocker list. "Measured" means read there today; everything else is marked.

## Fixed: live could not load its Rust workspace

From 17:27:43 the root `Cargo.toml` named three crates that were not on live: `🪄️materialize`, `🎛️adjust` and `🔁️resample` under `🧰️framework/🔨️modules/🔲️pixels/`. Cause, according to the coordinator: m18 had them complete, but its sync was busy checking a 9.2 GB git pack and sent `Cargo.toml` first. The coordinator brought them over; all three manifests were on live at 18:00.

## Update 19:07, after the readiness landing (18:43)

- **The stages are still held.** m02, m07, m13, m15, m21 and m22 still wait for the macOS permission of the machine to be settled and for their release. No stage run has ended or started since the landing.
- **m16 and m17 report again.** Their records are fresh. m17 says it is running native. The table and the user steps are corrected for both; the other rows are from 17:50.
- **`--on=any` for cargo:** still only m11 is ready without withholding `cargo`, and it still does not serve.

## Table

"Held" means the stage waits for the release by the coordinator ("waits until the macOS grant of this machine is settled").

| Machine | Cause | Who | Next step |
|---|---|---|---|
| m01 | **Off on purpose, not a fault.** Readiness was switched off by an operator (`SEMIO_READY=off`); agreed with the coordinator on 2026-12-22 | nobody | Leave it off |
| m02 | Held at native. Last failure 08:18: a module was missing on live | order | Release by `stage-release-order-2026-12-22.md` |
| m03 | Sync is off and the healer leaves it off; record 12 h old | order | Save its reverted manifests, then decide on sync. Package A corrects the text |
| m04 | Like m03; record 34 h old | order | Like m03 |
| m05 | Windows. Boot restarts without getting through ("starting"), and the store offers no native binary for it. Half-updated tree | code, order | Save manifests, then complete its tree. Whether its sync is off is not confirmed |
| m06 | Fleet store not mounted; silent for 17 h | user | Step below |
| m07 | Held at fleet-host. Native passed at 11:04, repo-mcp at 14:32 | order | Release by `stage-release-order-2026-12-22.md` |
| m08 | Native failed at 09:18: operation catalogue differs from its source | code | Retry after the release. If it fails again, regenerate the catalogue |
| m09 | Not in the roster, never enrolled | order | Enrol it or drop it from the count |
| m10 | Native ended after 40 min without progress (04:54–06:02). Its image was too full before; it has been restarted since | code | Package B, then retry. The cause of the hang is not proven |
| m11 | Native and repo-mcp passed. Only worker-status is missing, waiting for a macOS permission | user | Click Allow (below) |
| m12 | Its old installed launcher refuses every call. Live is already fixed | user | Step below |
| m13 | Native passed at 08:41. repo-mcp failed at 10:29 for lack of disk (13.61 of 17.5 GiB). A later run wrote a log at 14:35; its result was not seen | order | Release by `stage-release-order-2026-12-22.md`, then check |
| m14 | Native failed at 10:12: `semio-framework-repo-cache-custody` did not compile | code | Retry after the release |
| m15 | Held at fleet-host. Native passed at 08:58, repo-mcp at 13:10 | order | Release by `stage-release-order-2026-12-22.md` |
| m16 | Back since this evening, with a running sync service and fresh records. Ready, but withholds cargo, tools and run: native failed at 18:07 because its image needs 27,890 MiB and only 19,040 MiB were free | order | Free disk first, then release native |
| m17 | Back since this evening. Held at native; its last native run stalled at 19:15 because no sealed snapshot existed and the live tree could not be promoted. Its set-aside rounds are saved (383, per the coordinator) | order | Release native after the promotion |
| m18 | Native failed at 07:13 on an import that was missing on live. Live is fixed since 07:25 | order | Retry after the release. 34 GiB free, the floor is 41 |
| m19 | Retired | none | None |
| m20 | Native failed at 07:35: no finished build could be adopted | code, order | Retry after the release |
| m21 | Held at worker-status. Native and repo-mcp passed. The last failure was waiting for a macOS permission | user | Step below, after its manifests are saved |
| m22 | Held at native. Last failure 08:35: a module was missing on live | order | Release by `stage-release-order-2026-12-22.md` |

Serving: m10, m18 and m21 report that they serve. m02, m07, m08, m11, m13, m14, m15, m20 and m22 report "not serving until promoted"; `serving-fix` addresses that.

**Correction on m18:** I first reported that m18's copy was half synchronised. In fact live itself lacked the name until 07:25:34, when fleet-blockers landed the missing halves; at 07:33:07 the file that imported it was reverted as well (times from fleet-blockers, from the store journal).

## Steps for the user

**Before m01, m03, m04, m05, m06, m10, m12, m21 or m22 comes back**, its reverted manifests must be saved or marked unreadable (rule in `worker-recovery-0622.md`). Otherwise the machine overwrites its own unpublished versions as soon as it syncs. m01 is saved. The coordinator gives the go for the others. **m11 is not on that list and can be done now.** m16 and m17 have come back and need no step any more. The steps come from `worker-recovery-0622.md`; I did not try them.

- **m11:** Unlock the Mac and click **Allow** in the open window, or switch on the same entries in System Settings.
- **m21** (after the go): In Terminal, run `ps -o pid,pgid,etime,command -p 27666`. If it shows a repo, bun, cargo or boot process, run `kill -TERM -<number in the PGID column>`. Then unlock the Mac and click **Allow** as on m11.
- **m06** (after the go): In Terminal, run `sudo launchctl kickstart -k system/tech.semio.fleet.store-mount`, then `mount | grep semio-store`. If the second command prints nothing, send the output of `sudo launchctl print system/tech.semio.fleet.store-mount | tail -20`.
- **m12** (after the go): In Terminal, run `mv ~/.local/share/semio/launcher/bin/repo ~/.local/share/semio/launcher/bin/repo.old`. The service then starts by itself. This replaces the older advice to delete `node_modules`.

## m01: why readiness is off

- **When and why:** switched off around 2026-12-16, after macOS paused Codex because the machine ran out of application memory. m01 is the workstation someone works on. Readiness, graph server and owner pool were switched off; sync stayed on. Source: `coordinator-state.md` in ticket `26/12/07/BUILD-SEMIO-TECH-PLAY-ON-WORKER`. The incident note it links to is no longer on live, so the exact time is not confirmed.
- **Now:** the switch is still set (its role record of 17:18 says so). Nothing was changed.
- **Decided (coordinator, 2026-12-22):** it stays off and m01 counts as "off on purpose", not as a fault. If m01 should build again, turn on readiness alone first, at a time when nobody works there and after the memory admission work has landed. Keep graph server and owner pool off, and watch memory for one native stage.

## Why `repo fleet run --on=any` got no worker

My `cargo check` waited from 17:14 to 17:29 and ended with "queue". No worker could have taken it:

1. **Only m11 was a candidate.** A worker must be ready and must not withhold `cargo`. At 17:54, m08, m10, m14, m18 and m20 were ready but withheld `cargo` until their native stage passes. m02, m07, m13, m15, m21 and m22 were waiting in held stages.
2. **m11 did not serve.** The scheduler excluded it as "not-serving": it offered recovery jobs only, because its new implementation was not promoted. It was still so in all eight samples from 17:54:00 to 17:55:07.

The worker states were measured 25 minutes after the end of the run. That they were the same during the run is an inference; the exclusion of m11 is in the run's own output.

**What helps:** releasing the stages gives the workers `cargo` back, and `serving-fix` lets them serve. I expect that both are needed: with the release alone the workers are ready but often not serving, with the serving fix alone only m11 is a candidate. Until then, `--on=any` for cargo, tools and run mostly waits in vain.

**Two defects around it:**

- The run never said any of this. Package `c-waiting-reasons` prints the reason per worker when the wait starts and when it runs out.
- Workers advertise `cargo`, `tools` and `run` to the scheduler even while they withhold them, and then refuse the job (measured on m10). The fix belongs in two files of `serving-fix`, so it goes to that package's owner (g1-server-1293).

## Packages

All are in `~/.local/share/semio/readiness-causes/` on the hub, with a README, manifests and rollback copies.

- **Landed on 2026-12-22:** C at 19:30:55 and B at 19:33:42.
- **After landing, in live:** C's test file 4 of 4. B's tests 56 of 57; the failure is the image watch rules test, red before the landing as well (g1-server-1291). In the 10-minute watch no landed file changed and the hub's records stayed current. Workers were briefly "waiting" while they reloaded their roles; at 19:43:57 seven were ready, as before. m17 and m21 were in such a reload at the last sample.
- **m10** has been silent since 19:33. Its long turn began around 19:28, before the first package landed, so the landing is very likely not the cause. fleet-freeze is looking into it.
- **B takes effect only with the next native build** (capture about 07:35 on 2026-12-23). A is in that build only if install A has landed before the capture. C is TypeScript and works at once.
- **Not landed:** A. Install A changes the same files, so A was merged with it (`a-on-install-a`) and lands with install A.

What they do:

- **a-sync-hold** (7 files): the native `why-not-ready` says when the healer holds a machine's sync off (m03, m04).
- **b-failed-runs** (5 files): kept failed build runs give way when a build is waiting for space (m10). This changes a tested retention rule on purpose.
- **c-waiting-reasons** (6 files): `repo fleet run --on=any` names why each worker cannot take the job.

## Blocker triage

- **17 marked as duplicates:**
  - g1-m13-256: g1-m14-13, g1-m15-72, g1-m14-39
  - g1-m12-1051: g1-m18-415, g1-m06-193, g1-m07-450, g1-m20-258
  - g1-m11-502: g1-m10-611, g1-m12-1146
  - g1-server-1245: g1-m12-1147, g1-m12-1252
  - g1-m13-155: g1-m13-157
  - g1-m06-9: g1-m06-2, g1-m06-4
  - g1-m22-19: g1-m18-465
  - g1-m21-284: g1-m14-379, g1-m18-549
- **8 resolved**, each because the same stage later passed on a machine that had reported it: g1-m11-574, g1-m21-284, g1-m21-174, g1-m11-502, g1-m20-365, g1-m20-243, g1-m22-19, g1-m21-228.
- **3 new:** g1-server-1293 (workers advertise jobs they withhold; for the owner of `serving-fix`), g1-server-1281 (every supervisor restart confirms the same old failure again, so scores partly count restarts; for fleet-blockers) and g1-server-1291 (a test of the image watch rules is red on live).
- **My error:** g1-server-1281 first gave wrong times for the m10 run. The correction added one confirmation that is not a real recurrence. The note with the cause on g1-m14-418 added another one.
- **Not merged:** 95 groups of open blockers share the same text. Only the clear cases were marked.

### The ten most expensive open blockers

Ranked by score at 17:52. Because of g1-server-1281 the scores are too high for old failures.

| Blocker | Confirmations | What | Proposal |
|---|---|---|---|
| g1-m13-256 | 320 | No finished build can be adopted (incompatible), so every worker compiles for itself | Make the hub's release adoptable. Today's logs say why it is not: "native inputs are not recorded (build script outputs unreadable)" (m07, m11, m13, m15, m21) and "the record carries no release members" (m21) |
| g1-m12-1051 | 187 | Same, "unrestorable"; last seen 12-21 | Same work. Close it when a worker has adopted a release |
| g1-m16-474 | 196 | FleetHost is not executable; last seen 12-21 23:29 | fleet-freeze. Close it when worker-status passes on m16 or m18 |
| g1-m16-470 | 59 | Operation catalogue differs from its source; m08 failed on it at 09:18 today | Check in the first native stage after the release; regenerate the catalogue if it recurs |
| g1-m11-364 | 89 | worker-status service does not answer | fleet-freeze, together with the macOS permission |
| g1-server-1245 | 108 | Old launcher refuses every call on m12 | Fixed on live. User step on m12, then close |
| g1-m20-274 | 33 | A module was not found (the readiness wrapper) | The file is on live now. Close it after repo-mcp passes on m20 |
| g1-m21-338 | 32 | worker-status waits for a macOS permission | User step; report it as "waiting for the user", not as a failure |
| g1-m21-60 | 57 | Build image exists but is not mounted; last seen 12-20 | Native has passed on m21 since. Close it if it does not recur after the release |
| g1-m10-413 | 12 | No finished build can be adopted (bad signature) | Same work as g1-m13-256; check how the hub signs |


## Not verified

- No machine was touched, so none of the retries or user steps is tested.
- Why m10's run stopped making progress is unknown; its full log cannot be read through the gate.
- An earlier local `repo cargo check` ran generators in the live tree before it failed. Whether it changed tracked files was not checked.

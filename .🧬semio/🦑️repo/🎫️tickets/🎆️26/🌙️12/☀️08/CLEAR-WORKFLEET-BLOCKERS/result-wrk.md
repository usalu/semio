# WRK: m06 launchd service missing, m01 refused, m05 timeout, worker digest check (14 Dec 2026, 03:30 to 03:55)

## Done
### 1. Why `tech.semio.fleet.replica` is missing on m06 (not provable, one product defect found)
Facts (gate `status`, `restart-replica`, store files of g1-m06 under `v1/origins`, heal audit rows; no file of m06 was read):
- `restart-replica` on m06 answers `Could not find service "tech.semio.fleet.replica" in domain for user gui: 501`. The domain exists, the label is not loaded. The mesh agent of m06 is alive (gate answers, uptime 6.4 days, no reboot). So only the replica agent left launchd.
- The last life of the m06 daemon: it started 03:01:20, boot state written 03:01:42, `activity.json` 03:01:42, `mesh.json` 03:00:54 (`service: running`), then nothing. The daemon lived about 60 s and was ended from outside (boot state frozen at phase `waiting`, no replicaPid, health/ready files stale). At 03:22:42 the healer of m15 already got `Could not find service`; at 03:23:43 the healer of m03 ordered a directed restart that nobody on m06 can execute (no daemon). The m06 shim.txt still ends at 22:36Z (the 23:36 directed restart, exit 75) and `status.boot.shim` shows no later `starting` line.
- Candidates, ruled by the code:
  - Boot 39/40/41 program, installer of the statfs reader, supervisor: none of them contains any `launchctl`, `bootout` or plist removal (`grep` over entry, supervisor, mesh: only `migrateAgentV1` rewrites the program array, never removes). Boot 41 (VER) was written 03:03, after the death. Ruled out as the remover.
  - The only product code that boots the replica agent out is the reload helper of `maintainServiceDefinitionV1` (🗺️topology/🛠️service, started by the daemon `keepService` after every boot-program check; it waits 5 min quiet and "a sidecar is restarting"). A difference that was blocked all night by busy sidecars (m06 sidecars `parked`, roles waiting/backoff) is applied at the first moment the sidecars are quiet: that is right after a fresh daemon start, which matches "daemon dies 40 to 60 s after its start". Provisioning (`provision/🐚️.sh` `stop_services`, `install_agent`) is the other `bootout`, run only by a person with sudo.
  - Defect found in the helper script (product, fixed below): `swap` ran `bootout`, waited at most 30 s for the label to leave launchd (the replica agent has `ExitTimeOut` 30 s and a draining daemon can take longer), then called `launchctl bootstrap` ONCE and ignored its status. While the old job is still exiting `bootstrap` is refused (error 5), but `settled` only asks `state = running` / loaded, which the exiting old job still answers: so the helper wrote `applied`, and when the old job finally left, nothing was left. Result: a machine without its agent, exactly the symptom ("A machine is never left without its service definition" held for the plist file, not for the loaded job).
  - A person logging out, a macOS update or `launchctl bootout` by hand cannot be excluded from here. NOT proven: m06's `service-definition/result.json` and `reload.log` would settle it (steps in operator-actions-1212.md, M06 14 Dec).
- m01 shows the same shape (daemon pids 1213/sshd 1228 at 01:30/01:42 = freshly rebooted, last write 01:42:08, directed restart ordered 03:21 never executed).

### 2. Product fix (no cargo, bun tests only)
- 🗺️topology/🛠️service/🟦️.ts + 🧬️schema/🔣️.json: `reloadScriptV1` now waits until the old job has left (`unloadSeconds` 90, longer than ExitTimeOut), retries `bootstrap` until launchd accepts it (`bootstrapSeconds` 60), treats a refused `bootstrap` as unsettled (restore the previous plist, bootstrap that), and checks at the end that every item is loaded (one last bootstrap, else outcome `failed`). Limits live in the schema (`Limits`).
- 🔁️replica/🧷️sidecars/🕸️mesh/🟨️.mjs + 🟨️.d.mts: new `meshRegisterReplicaV1`; `meshRestartReplicaV1` (verb `restart-replica`, also used by `adopt` and by every healer) now loads the replica agent again (`enable`, `bootstrap`, retried up to the confirm window) when launchd does not know it but its plist is in `~/Library/LaunchAgents`, instead of failing on `kickstart`. No effect on a machine whose agent is loaded.
- Tests: topology 🛠️service tests (two new: slow-exiting old job with a stubbed `launchctl`, refusing service manager gives `failed`): 15 pass, 2 skip (real launchd skipped with SEMIO_REAL_LAUNCHD_TESTS=0), 0 fail. Mesh tests (one new: missing agent with plist is enabled and bootstrapped before the plist-less/loaded cases are left alone, `restart-replica` registers instead of kickstarting): 26 pass, 0 fail. The new reload test read the old script as red by reading (single bootstrap, no `bootstrapped` marker); I did not run the old script.
- Healing m06 through a verb is NOT possible today: the gate on m06 is the old one and a dead daemon cannot receive the new gate (it comes with the next snapshot/adopt). Person steps are in operator-actions-1212.md (M06 14 Dec). After the install, `restart-replica` (and every healer's restart) on any machine registers a vanished agent by itself.

### 3. m01 and m05
- m01: `ssh ... port 22977: Connection refused`. The machine is up (refused, not timed out) but nothing listens: the mesh agent is not loaded. m06's own probes at 03:58 show the same (`reason: refused`). Last daemon write 01:42:08 (attest, code db35dbfc), freshly booted (low pids). Most likely the Mac restarted at about 01:28 and its agents are loaded only in a GUI session (login window after restart, or the session ended). Nothing a gate verb can do: no listener means no gate. Person: at the screen log in (or `ssh` as the account) and run the steps in operator-actions-1212.md (M01 14 Dec). m01 stays retired (RVT).
- m05: `Operation timed out` on 192.168.178.65:22977. Unchanged Step C: Windows without `sshd.exe` (`mesh.json`: service `unsupported`, sshd pid none; the roster entry still refreshes, so its daemon is alive and it logs in to others, e.g. m06/m01 `Accepted publickey from 192.168.178.65`) and no inbound firewall rule for 22977. Needs a person at the machine (Step C, 5 minutes). Not healable remotely.

### 4. Worker attests (`v1/origins/<m>/attest.json`, read 03:48)
| worker | attest written | code = daemonDigest | publishGround | note |
|---|---|---|---|---|
| g1-m03 | 03:48:09 | 7d073714cf26 | ok | |
| g1-m12 | 03:48:09 | 7d073714cf26 | ok | |
| g1-m14 | 03:48:10 | 7d073714cf26 | ok | |
| g1-m15 | 03:48:00 | 7d073714cf26 | ok | |
| g1-m08 | 13 Dec 21:30 | 0931664537ce | absent | daemon 7d073714 is up and healthy (health code 7d073714cf26, alive 3 min, boot program 39, sidecars attesterReady) but has not attested yet; its heads still blob-missing (BLB2), so its first attest may take longer: recheck |
| g1-m17 | 14 Dec 01:10 | db35dbfcb9f7 | absent | `restart-replica` answered, but `status` shows no daemon and `blocked: .cache/f/boot/beat.json` (read does not return within 25 s): the Documents permission prompt or iCloud hold of old Step D is back; the daemon cannot start until a person clicks Allow / the read returns |
So: m03, m12, m14, m15 picked up 7d073714cf26 and attest `publishGround: "ok"`. m08 and m17 did not (yet).

## Verified by
- gate `status`/`stopped`/`restart-replica` on m06, m01, m05, m03, m08, m12, m14, m15, m17 (🗑️generated/wrk), store files read, bun tests above.

## Not done
- m06, m01, m05 healing (no verb can: see above). No lift, no adopt, no retirement change. No cargo started. Cause of the m06 vanish unproven (needs `result.json` and `reload.log` of m06).
- INSTALL REQUEST (WRK): 🗺️topology/🛠️service/🟦️.ts and 🧬️schema/🔣️.json; 🔁️replica/🧷️sidecars/🕸️mesh/🟨️.mjs and 🟨️.d.mts (the gate copy on every worker is refreshed by the daemon's provisioning/boot refresh; the reload helper script is rendered by the daemon code, so a new snapshot + restart-replica on each worker is needed; m06 and m01 need the person steps first).

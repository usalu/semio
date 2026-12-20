# m21 startup hang since 19:20:51 (UTC+1)

Read-only investigation. Worker calls used: status and log (m21, m20, m22, m17), status (m03, m06, m10, m13). Store read: native records and signatures, origin files. Raw answers are in /private/tmp/claude-501/s/987926394926/scratchpad/m21hang.

## 1. Timeline on m21 (log times are UTC, add one hour for local)

- 13:59 native b39454b64376 staged, daemon restarted onto it. Normal.
- 16:23 to 17:01 the installed mesh gate was "put back (restored)" about 30 times, one to three minutes apart. Something rewrote it repeatedly. Not proven related.
- 18:20:25 daemon: "New code 6159301cc972 is being checked" (the gate record of the new native, written about 18:20:18).
- 18:20:45 daemon: "Restarting for new code"; 18:20:51 daemon stopped, boot program exits 75, shim restarts in 1 s. attempts.txt last entry 18:20:51.527 "worktree - exit 75".
- 18:20:52 shim notes that its own shell cannot list the cache images folder, runs the image opener (returns within the same second), then starts `repo boot.mjs`.
- 18:22:24 no sign of life after 90 s, stopped. 18:23:55 cached bun with boot.mjs, same. 18:25:27 `repo` with boot.prev.mjs, same. 18:26:58 bun with boot.prev.mjs, same. 18:27:00 the loop begins again (still looping at 19:28).
- Nothing was written by any of the four starts: no state.json (state.json is still the old daemon's, phase "running", pid of the old process), no notes.txt line (last one 17:01), no attempts.txt line, no stall.json. So the process never reached its first `say` or first state write.

What boot.mjs does before the first state.json write (first write is `state.set({step:"channel"})` in runBootV1):
1. Module load: reads its own bytes; imports the statfs reader, the gate liveness module and the gate-closure module from the entry directory (all below ~/Library/Application Support/semio/fleet).
2. main: entry.json, rotates ~/Library/Logs/semio-fleet-replica.log (stat, maybe copy), then runBootV1.
3. runBootV1: `attachFixedImagesInBackgroundV1` does a synchronous `existsSync` on a file INSIDE the worktree (~/Documents/semio/...fixed-images). This is the first access to the protected folder, on the main thread, and it is the only step that is known to block for a long time in a missing-consent state. Then watchdog thread, timers, async store read of the directive (network volume, async, cannot block the first write), a statfs of the home volume, then the first state write.
4. The new native binary is not touched before that write. It is loaded only later in `cycle` (adopt-native, gate-native, then spawn).

Which can block for 90 s:
- Consent on ~/Documents: yes, step 3. Fits the 90 s silence and the shim's own message. Also fits that notes and state stayed empty.
- /Volumes/semio-store (NFS): reads of it are asynchronous and come after the first write. Unlikely. (It is mounted on m21 per status.)
- Cache disk images: attach is a separate background process in boot.mjs and bounded 180 s in the shim; the shim returned within one second each time. Not it.
- Lock: the lock holder check (exit 74) is in a different path and would print a note. Not it.
- Loading the new binary: not before the first write. Cannot explain bun and boot.prev.mjs, and bun does not load it at all. Not it.

Fits bun and boot.prev too: only a cause below the program (consent or the identity of the process chain, or the shared working directory and files in the worktree). Not fitting: anything specific to the new native or to the new boot.mjs.

## 2. Comparison

| worker | OS | boot runtime at last start | note |
|---|---|---|---|
| m21 | 27.3 | `repo` on PATH, then bun | hangs |
| m20 | 27.3 | launcher (17:48 UTC) | native b39454 staged 17:48 by an "adopt" order ("The order adopts the code of the store") |
| m22 | 27.2.1 | `repo` (17:58 UTC) | same adopt order at 17:58, native b39454 staged at that moment |
| m17 | 27.2.1 | `repo` (18:17 UTC) | runs; cert of its own earlier native "semio-g1-m17.fritz.box" |
| m03 | 27.3 | launcher | built b39454 itself ("Uelis-Mac-mini-2.local") |
| m10, m13 | 27.2.1 | launcher | took b39454 14:21 to 14:57 local |
| m06 | not in identity list | cached bun | took b39454 15:00 local, works |

Signers of the natives in the store: 2f31 and 4a2c g1-server; 3dc6 m17 ("semio-g1-m17.fritz.box"); 5191 m08; b39454 m03 ("Uelis-Mac-mini-2.local"); 6159 m21 ("Mac.fritz.box"). Four different certificates were rolled through the fleet today as the daemon binary. The fleet native upgrade only writes entry/native/repo; nothing in it touches ~/.local/bin/repo or the launcher (no hit in the native or entry sources).

m20 and m22: the logs only reach back a few hundred lines, so the morning hang cannot be seen. What is visible: both restarted at 17:48 and 17:58 UTC together with an adopt order and then ran with a runtime that was not replaced. How they recovered is not recorded. A person answering a consent dialog is possible but not provable from here.

I cannot see on m21 which file `repo` is, its signer before 19:20, or its macOS consent entries.

## 3. Certificate theory

For:
- README: the consent is per path and signature; a runtime started directly is its own responsible identity; the shim message names this very case.
- The first protected-folder access is the first blocking candidate and happens before any write.
- m21 was the only worker that ran a local install (which by README replaces ~/.local/bin/repo, the runtime `repo` that the shim used) right before the hang.

Against:
- Four certificates in one day as daemon binary, taken over by 14+ workers (launcher, bun and `repo` users) with no hang. A new certificate for the native alone is proven harmless.
- m21 signed with its own certificate. The name "Mac.fritz.box" is derived from the host name when the certificate was made; the current name is semio-g1-m21.fritz.box. The certificate is made once and reused (README, machine identity code), so it probably is an old one, i.e. the new `repo` may carry the SAME certificate as the one before. Then a designated requirement of identifier plus certificate leaf would be unchanged.
- bun did not change and hung too. Only explained if bun was never itself consented (it may be consented through the `repo` parent chain only), which is unproven.
- m17 logged the same "shell cannot list the cache images folder" line and runs; the line is not a symptom.

Proven: all four starts block before the first state write and before the first note; boot.mjs, boot.prev.mjs and two runtimes behave the same; the native is not loaded yet; the shim loop is still running at 19:28.
Likely: a protected-folder or identity block (process chain responsible for the file access changed at 19:20 on m21: replaced `repo`, or a rebuilt or re-signed helper app), not the new native itself.
Cannot be known from here: the signer of the old `repo`, whether a dialog is pending on the screen, what recovered m20 and m22, why the gate flapped 16:23 to 17:01.
Better explanation: none with evidence. Candidate to check by a person on m21 in one minute: `codesign -d -r- ~/.local/bin/repo`, `ls -l` of it, and whether a Files and Folders dialog is on screen.

## 4. Fallback

Existing:
- shim (🐚️.sh): per round tries launcher (only with fitting consent marker), `repo`, cached bun, bun, each with boot.mjs then boot.prev.mjs; each trip costs 90 s plus 3 s kill; then waits 2 to 60 s and repeats for ever. It changes runtime, never the binary.
- boot.mjs: if the native daemon does not start it writes gate ok:false and runs the script daemon; if worktree code does not start it runs last-good code. Both live inside the boot program, after the first state write.
- stageNativeV1 replaces native/repo by rename and does not keep the previous binary (only Windows moves one aside, and deletes it). The store keeps the last four natives.

It did not help because the hang is before the boot program reaches those branches, and none of the shim rounds changes the thing that is stuck. There is no return to the last working native or boot program after repeated failed starts at shim level, and there is nothing to return to: the previous bytes of `repo` are gone.

Smallest change (not written): in 🐚️.sh only.
- After a start passes the watchdog (state.json shows its pid) record `entry/runtime.good` with runtime path and sha256 of the file; try that runtime first while the sha256 still fits.
- After one full round of trips write `entry/start-hang.json` (runtime, sha256, `codesign -d -r-` output on macOS, time, programs tried) so the `log` verb shows it; add the file to the closed `Policy.log` list in the mesh schema.
- Optional: keep the previous consented runtime bytes next to it under a name with the same designated requirement is useless, because consent is per path; so only recording and ordering are safe to do.
Test, language-agnostic: a shell harness in 🥾️entry/🧪️tests with stub runtimes (one that sleeps, one that writes state.json with its pid), `SEMIO_BOOT_WATCHDOG_SECONDS=2`, assert order of tries, the receipt content and that the good runtime is first in the next round.
Rollout: boot.sh is installed by the boot channel only when bootVersionV1 is raised (56 to 57; refresh needs a higher version and a different boot.mjs hash). The raise rolls out to every worker by itself, in one step, through the channel, and each boot program exits 75 to re-exec the new shim. No new native is needed. m21 itself cannot take it while its boot program does not run.

## 5. Risk of the coming release (built and signed on g1-server)

- The daemon native alone is safe by evidence in section 2.
- Danger is any step that replaces a runtime path whose consent was given for another certificate: ~/.local/bin/repo (`repo run repo-mcp:install`, the release step) and the launcher seed. If the release installs g1-server-signed `repo` or launcher over those paths, the machines that have a consent for the old signer would block at their next boot, as m21 may have. At risk: those that start `repo` from PATH (m21, m22, m17 at last start) and those whose launcher gets rebuilt; machines on bun (m06) only if bun is replaced. 14 launcher workers are protected only while the launcher file stays byte-identical, because the marker holds its sha256 and a rebuilt launcher needs a new dialog on a screen nobody watches.
- Safe test before promotion: do not use the mesh `adopt` on all. Stage the release native on two workers that did not build it with `boot.mjs stage-native --binary <file>` (writes only entry/native/repo; boot runtime untouched; store still holds the previous four natives for return), watch `status` and `log` for 10 minutes (shim last line, state, exits). Separately test a replaced `repo` or launcher on two machines that have somebody present who can see a dialog, and check shim.txt for a "showed no sign of life" line. Promotion today is proven by the publisher itself; require proof from two other origins, with different certificates, before `promoted.json` is written.

# Follow-up: healer restarts

Sources: healer code in 🔁️replica/🧷️sidecars/🚑️healer (🟨️.mjs, 🔁️loop/🟨️.mjs, policy in the two 🧬️schema files), store /Users/Shared/semio-store/v1/fleet/heal (audit, leases, loop, wedged), status of m06, m17, m21 at about 20:35 local. Read-only. Times are local.

## F1. Rules that restart a service or replica

Every peer is watched by two healers (rendezvous hash of peer and healer among the machines whose mesh state is under 10 min old). A healer takes a lease on the peer before any action (except the "no usable MAC" wake refusal and the operator-only report), at most 12 actions per hour per healer. Policy values are a constant inside the schema.

| rule (verb) | condition | cool-down |
|---|---|---|
| restart-wedged (restart-replica) | replica pid alive and health.json 10 min or older and no daemon beat younger than 10 min (or no boot state and blocked in step boot) | 15 min |
| rebaseline (receive-only restart) | same wedge, a restart-wedged was already done 5 min or more ago | 1 h |
| restart-replica | peer not making progress and attestation 20 min old or stalled | 1 h |
| adopt-code | not progressing; no daemon digest, or upgrade record stuck 1 h, or older boot version without record; states exhausted, recovering, failed, waiting | 3 h |
| restart-ready (loop rule) | ready.json 30 min old while attestation is fresh (loop-stopped), replica exhausted, or starting for 15 min; max 3 attempts in 6 h, then an operator report and a 6 h hold; roles-off 24 h; peers with sync paused (sync-held) are not judged | 30 min |
| direct-restart | peer with no usable roster entry (or stale one), attestation 20 min and clock 1 h old; writes supervisor-restart.json; mode restart, adopt-store after 1 h behind, rebaseline after 24 h | 1 h |
| resume-agents, reap-zombies, end-orphans, collect-disk, wake, escalate | not restarts of the replica | |

restart-wedged and restart-replica both call the same gate verb. m21 matches restart-wedged permanently: its health.json is 74 min old, the wedge record in fleet/heal/wedged names m22 as observer.

Today's actions (start rows in the audit; format: time, rule, acting healer):
- m06: 05:40 wake (m03); 08:24 rebaseline (m13); 15:32, 15:57, 16:29 restart-ready (m13); 20:12 restart-replica (m13). m06 restarted at 20:12 with bun and works (status: running, 22 min, no failed attempt). So a restart under bun on m06 is proven harmless.
- m17: restart-ready 08:42 and 08:44 (m22); 09:17, 09:50, 15:27 (m06); 14:46 (m21); 19:50, 20:02, 20:20, 20:26, 20:29 (m20). All are readiness restarts, no replica restart. Loop memory now: loop-stopped, 1 attempt, m20.
- m21: 04:26 and 04:48 restart-wedged (m22); 04:29 and 04:49 restart-wedged (m06); 04:35 rebaseline and 04:38 restart-replica (m01); 14:00 restart-ready (m06); 19:34 rebaseline (m22); 19:35 restart-wedged (m06); 19:37, 19:40, 19:45, 19:49 restart-ready (m22); 19:42 restart-replica (m22); 19:52, 20:09, 20:25 restart-wedged (m22); 20:06 escalate (m22, failed by design). m21's replica pid changed from 71926 to 20616 at 19:35 and it still loops in the shim.
- m22 (acting: m01, m08, m14, g1-server): restart-wedged 37, restart-replica 13, direct-restart 9, rebaseline 9, restart-ready 1, escalate 19 (my count of started rows, 69 restart-like rows, not 62; the difference may be the counting of rebaseline or cut-off time).
Not shown: times of m22 rows; they come from the same audit files (g1-m01, m08, m14, g1-server).

## F2. Keeping healers away from m06, m17, m21 without touching those workers

There is no pause, hold, suspension or per-peer switch in the healer code. A search of the healer sources finds only: the lease, the loop memory states, the global policy constants, and the retirement record. So everything below is a use of an existing mechanism, not a supported "do not touch" feature.

1. Lease record `fleet/heal/leases/<peer>.json` with holder `operator`, any token, action `hold`, untilMs far in the future (the format is `{version:1,holder,token,action,untilMs}`).
 - Who honours it: every healer that runs `healAcquireLeaseV1` before acting, i.e. all steps listed in F1 (restart-wedged, restart-replica, rebaseline, adopt-code, restart-ready, direct-restart, collect-disk, resume, reap, orphans, escalate, wake with a usable MAC). Evidence for older healers: audit rows "skipped, <holder> holds the lease" written by m01, m04 and m20 (also m02..m18, server). No such row from m22, so m22's behaviour is not shown; that is a gap.
 - Switches off: ALL healer help for that peer (also disk collection, zombie reaping, wake, adopt). Healers write a "held" audit row every round. The worker keeps serving, taking jobs and reporting; that does not depend on healers.
 - Undo: delete the file (or set untilMs to the past). Risk: forgotten hold on a full disk; leases are not cleaned by a human-visible timer. Also a healer that replaces an "expired" lease is unharmed. This is the only option with a per-peer effect on all healer code present; I would call it the least bad.
2. Pause the synchronisation of the worker (`sync-off` with intent deliberate; m21 already has it, m17 has enabled false unmarked). Honoured only by the loop rule (state sync-held), so restart-ready and the loop restart-replica stop. restart-wedged, restart-replica, adopt-code and direct-restart ignore it (m21 proves it: it is sync-held and was restarted 8 times). It also stops the replica from publishing: bad for m17 and m21 with unpublished edits. It writes a file on the worker. Not recommended.
3. Retirement (`origins/<peer>/retired.json`). The loop rule treats a retired peer as ok; the main plan ignores it, so restart-wedged etc. continue. Receivers also stop applying that origin's puts, so unpublished edits would be refused. Probation after a lift makes every receiver watch the origin. Do not use.
4. Policy: `Policy.actions.<rule>.enabled=false` (or larger cool-down) is a constant compiled into every healer; no per-peer value, a code change, rolled out by raising versions; m01, m04, m20, m22 run old code and keep the old values until they take the new one. It switches the rule off for all workers. Side effect: the same for every worker.
5. A recent healthy state also helps: restart-replica and adopt-code are suppressed while the peer is "progressing" (activity record), and restart-wedged only fires when health is 10 min stale. A hung start (m21) therefore cannot be shielded by this.

Honest summary: only the lease record is per peer and honoured by old and new healers, and it switches off all healing for that peer. Every other lever is either fleet-wide, partial, or removes the ability to publish.

## F3. Design: stop healing a worker that hangs at start

Idea: a new typed state `replica-start-hang` in the loop rule (🔁️loop), reported once, attempts bounded, rare retry; the other rules do not restart a peer in this state.

Detection (pure function of one status answer plus memory): `shim.text` contains "showed no sign of life" or the shim line stays "starting"/"attaching" while `boot.state.startedAgeMs` is older than the last `shim.ageMs` by more than one watchdog round (the status shows a stale state.json: pid of replicaPid not equal to the pid inside the state) AND health age at least 10 min AND `replicaPid` present. Better and simpler: add to the status answer a field `boot.start.hangRounds` = number of consecutive watchdog trips from the new receipt `entry/start-hang.json` of the shim change in F4 above (runtime, sha256, designated requirement, time, rounds) and add the file to the closed `Policy.log` list.

Files:
- 🔁️replica/🥾️entry/🐚️.sh and 🟨️.mjs (receipt, raise bootVersionV1 to 57); 🔁️replica/🧷️sidecars/🕸️mesh/🧬️schema/🔣️.json (`Policy.log` list, status shape) and 🟨️.mjs (meshGateStatusV1).
- 🚑️healer/🔁️loop/🟨️.mjs and its 🧬️schema/🔣️.json (new state, new Policy values), 🚑️healer/🟨️.mjs `healPlanV1` (skip restart-wedged, restart-replica, adopt-code and direct-restart for a peer whose loop memory is `replica-start-hang`; the same rule in the Rust twin 🦀️.rs and the fixture), message keys heal.start-hang in `Messages` (en, de, with the likely cause: "the first access to a protected folder blocks; check the runtime file signature and the consent dialog on the screen of the machine").
- Healer fixture shared by the JS, Rust and Python twins.

Policy values (loop Policy): `startHangRounds` 3 (three tripped rounds in a row, about 5 minutes), `startHangMaximumAttempts` 1 (one restart attempt, then stop), `startHangHoldMilliseconds` 21600000 (report once, retry after 6 h; during the hold no restart of any kind), `startHangReportOnce` true (reportedMs set at the first report, not refreshed), `startHangRearmOnProgress` true (a state.json write with a new pid clears the memory). Operator notice names the runtime, its signer, the time of the last working start.

Language-agnostic test vectors (JSON fixture, input status plus memory plus nowMs, expected state/action/report):
1. No hang receipt, health fresh: ok.
2. rounds 2, health stale: restart-wedged as today.
3. rounds 3: state replica-start-hang, action none, report true, attempts 1.
4. Same, memory reportedMs set 1 h ago: report false, no action (hold).
5. Same, memory 6 h 1 min old: one attempt, report true again.
6. Peer in that state and wedged for 10 min: healPlan emits no restart-wedged, no rebaseline, no adopt-code, no direct-restart.
7. The peer writes state.json with a new pid after the hold: memory cleared, state ok.
8. sync-held peer with rounds 3: state stays sync-held (the deliberate pause wins) but the other restarts are still suppressed.
9. Older status answer without the field: treated as 0 rounds (no new state; not a compatibility layer, the field is simply absent).
10. Budget: with 12 actions already this hour, no action planned.
Third-party check for the pure function: a Python oracle (as for healWedgedV1) running the same fixture.

## Update 2026-12-20 22:05: m21 starts again

At 22:02:54 the healer of g1-m22 ordered a directed restart of m21. At 22:03:01 the entry shim started the same `repo` command as during the failed attempts, and the boot program wrote its first state after 74 s; the daemon started at 22:04:15, paused, and receives only ("this binary is not a sealed one of the store"). A loop turn took 7.6 s at that time, so the machine was heavily loaded.

Consequence: the earlier stops after 90 s without a sign of life may have been starts that were slower than the watchdog under load, not a consent dialog. Nothing in the log points to a person answering a dialog. The watchdog of the entry shim and the healer's notion of a hang should take the start duration into account (for example a longer limit while the load is high, and a progress mark from the boot program before its first state write).

# Follow-up 2: slow start or waiting dialog (read at about 22:06 local)

Sources: `log` of all reachable workers (m04, m05, m09, m18, m19 gave no usable service log), `status` of m01 to m22 (m09 and m18, m19 unanswered). Files: /private/tmp/claude-501/s/987926394926/scratchpad/m21hang/all and /st.

## G3. How far back the logs reach (data is incomplete)

The `log` verb returns the last 120 lines of the service log. Because of the periodic loop lines that is only 4 to 60 minutes: m01 4 min (21:01 to 21:05 UTC), m02 7, m03 27, m06 15, m07 25, m08 27, m10 57, m11 4, m12 7, m13 30, m14 9, m15 27, m16 9, m17 61 (20:04 to 21:05), m20 26, m22 26. m21 reaches back to 19:53 UTC (about 72 min) only because the log is nearly empty while it hangs; its earlier tail (fetched at 19:28 local) reaches 17:57 UTC. The shim file keeps one line only. So for m17, m20, m22 and all healthy workers no start of today is visible in the service logs except the last one, and the morning hangs of m20 and m22 are not in any log I can reach. The audit of the healers and the per-origin store files have no start timings.

## G1. Failed starts today

- m21: every failed start ended at the 90 s watchdog, 91 to 92 s after "starting": 18:22:24, 18:25:27 and 18:26:58 UTC (first round), and in the second window (19:53 to 21:01 UTC) 19:56:36 (repo boot.prev), 20:03:21, 20:14:04, 20:17:12, 20:23:57, 20:30:30, 20:33:38, 20:47:21, 20:50:30, 20:57:11 and the bun starts between them (their lines are cut by my filter but the following start is always 91 to 92 s later). Runtimes: `repo` with boot.mjs, cached bun with boot.mjs, `repo` with boot.prev.mjs, cached bun with boot.prev.mjs, in this order each round. Several rounds were cut short by directed or healer restarts (start lines at 20:07:36, 20:12:32, 20:38:34, 20:40:49, 20:45:50, 20:52:06, 20:55:40 without a closing line).
- m17, m20, m22: no failed start and no watchdog line in the reachable logs. Last starts: m20 launcher 17:48:35 UTC, m22 `repo` 17:58:07 UTC, m17 `repo` 18:17:11 UTC and, per its shim file, 19:58:55 UTC. Their morning hangs cannot be seen.

## G2. Durations of successful starts

Almost no complete start is visible in any tail, so no distribution of "starting" to first sign of life exists except for m21. What exists:
- m21: start 21:01:37 UTC with `repo`: first output 21:02:54.4, state write about 74 s after the start (value given by the coordinator). The next start of the same command at 21:03:01 reached its first note at 21:03:04.8, 3.8 s, under similar load (load 6.2 now). One start under 90 s, one at 3.8 s.
- From `status` for 15 workers whose current boot was started by the shim: time from the shim's "starting" line to the boot program's own start mark (`startedMs`, set at the beginning of runBootV1, before any worktree access): launcher n=12, median 0.05 s, 90th percentile 0.07 s, max 0.12 s; `repo` n=2 (m04 0.23 s, m17 0.07 s); bun n=1 (m06 0.06 s). Count over 60 s: 0, over 90 s: 0. This is not the time to the first state write, only to the program's main entry, but it shows that runtime loading is fast everywhere (load between 2 and 10 at the time). Split by load: m20 (load 10.2) and m22 (9.8) are as fast as m06 (2.1).
- Not available: duration to the first state write for any other worker; per-start load.

## G4. Verdict

For m21 the data point to a wait, not to gradual slowness:
- Eleven or more consecutive starts ended at the 90 s mark, in four runtime and program combinations, over 2.7 hours, then one start took 74 s and the next 3.8 s. A load effect would spread the durations; this is two plateaus (stuck, free).
- The cache-image opener step of the shim, which has a 180 s bound, hit that bound at 19:58:41 to 20:01:49, 20:04:27 to 20:07:36, 20:09:24 to 20:12:32, 20:19:17 to 20:22:25, 20:25:51 to 20:28:59, 20:42:42 to 20:45:50, 20:52:32 to 20:55:40 and 20:58:28 to 21:01:36 (UTC), three more times it ended at once with "found no runtime", and at 18:20:52 and 21:03:01 it ended within the same second. This step is a different program (bun on the opener in the worktree) so the block affects things outside boot.mjs too, in the same period. At 21:03 both unblocked together.
- The free state began at about 21:02:50 UTC, while the heavy load stayed (load 6.2 on m21, 10 on m20 and m22).
So: a waiting state that was released, not "slower than the watchdog". What released it is not recorded: a dialog answered by a person, or the end of a system wait (file access check, disk arbitration, a scan of the replaced binary) are both possible; a dialog is the leading single candidate because it fits the unblocking of two different programs at once, but nothing in the logs shows a dialog. The single 74 s start itself could be the tail of that wait or a slow start; it cannot be told apart.
For m17, m20 and m22 the data neither supports nor contradicts "slow under load": no failed start is in any reachable log.

## G5. Design: a signal before the first state write

Give the shim a progress signal that is neither the final state file nor the process id: the boot program writes `entry/boot.step` (one line `pid step atMs`, atomic rename) at defined points: `loaded` as the first statement of main (proves runtime and entry directory work), `worktree-access` immediately before the first access to the worktree (the image opener check) and `worktree-ready` after it, then the normal state.json. The shim's watchdog reads it (shell, no JSON parser needed) and also samples CPU time of the child with `ps -o cputime= -p <pid>`.

Policy values (environment names beside the existing `SEMIO_BOOT_WATCHDOG_SECONDS`): `firstMarkSeconds` 20 (no `loaded` line: the runtime cannot start, kill and try the next one); `stepSeconds` 90 (a step that is not left; a growing CPU time extends it up to `maximumSeconds`); `consentWaitSeconds` 30 (stuck in `worktree-access` with flat CPU: report `waiting-for-file-access` in `entry/start-hang.json` and do not rotate to other runtimes, because each one would raise its own dialog; keep waiting up to `maximumSeconds`); `maximumSeconds` 300; a second round only after a pause of 5 minutes instead of 2 s.

Test vector idea (stub runtimes, `SEMIO_BOOT_*` set to 1/20 of the values):
1. writes `loaded` at 0.1 s, `worktree-ready` and state.json at 0.7 of the step limit: no kill, no rotation (slow start).
2. writes `loaded`, then `worktree-access`, then sleeps: after `consentWaitSeconds` the receipt says waiting-for-file-access, the runtime is not killed before `maximumSeconds` and no second runtime starts.
3. no mark at all: killed at `firstMarkSeconds`, next runtime tried.
4. busy loop with growing CPU and no marks past `stepSeconds`: not killed until `maximumSeconds`.
5. `loaded` then exit 75 or 0: shim behaviour unchanged.
6. old boot program without `boot.step` (bootVersion lower): the plain 90 s rule applies.
Rollout needs bootVersionV1 raised (boot.mjs and boot.sh both change).

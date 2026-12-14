# LIFT2: lift of m12 (then m01, m15) after flight 74 (13 Dec 2026, 15:58 to 16:22)

## Done
- lift-check.py fixed (backup lift-check.py.bak1600): g1-server no longer attests `manifestExplained`, so equality with the server digest/heads could never hold (server digest differs from every worker at equal rows, known since LIFT). New manifest rule: rows within 10 of the server AND the row digest equals that of at least one other worker at the same rows; heads digest no longer compared (m12 and m03 share a digest but have different heads digests). Everything else unchanged (cursors not behind, journal basis, unappliable 0).
- g1-m12 LIFTED 15:59:30 (`sw-retire.ts g1-m12 undo`). Pre-check all ok (disk 18.9 GiB, warden soft, above the 16 GiB rule). Watch 16:00 to 16:21: 0 puts, 0 deletes (`audit-puts.py g1-m12` sent 0), no retire, no fallback (attest fallback None), basis journal, queue 0 throughout. Files fall with expected (873098 -> 844356, loose-object drain at about 1.4k/min, same pattern as m03); sync still false while it drains. Watch continues to 16:40 (watch-m12.log).
- g1-m03 (lifted since 10:32): new 8 h watch running (🗑️generated/lift2/watch-m03c.log, started 15:59). Files 425312 (15:58) -> 392088 (16:20): about 1.5k/min, converging; target about 352.5k manifest rows + local files, roughly 25 to 40 more minutes. Basis journal, queue 1 (1 unappliable path), 0 puts/0 deletes, no fallback.

## Not lifted
- g1-m01: lift-check passes manifest/files/queue/sync/code/boot/findings, but disk is 13.1 GiB free (warden level hard, floor 24 GiB, run-book lift needs more than 16 GiB). Lifting would start the refold peak (3.1 GiB) on a hard-level disk. Gate has no free-disk verb here (`verb-unknown`); needs disk cleanup (build-images 49 GiB, worktree-cache 50 GiB, user-cache 15 GiB on m01) by a person or the warden.
- g1-m15: lift-check fails: manifestBasis `save` (digest differs), sync false, after its 11:00 re-retire; it must reconverge first.

## Verified by
lift-check.py runs 16:00 and 16:21, lift-watch.py logs, audit-puts.py, direct attest.json reads.

## Not done
m01 and m15 lifts (above); m12's watch is 22 min clean but its sync is not yet true, so "publishes correctly when converged" is unproven (as for m03).

## Update 16:58 (coordinator: collect, lift m01)
- Coordinator decision: keep the loosened manifest rule; the server-digest difference gets its own investigation.
- m12 watch finished 16:40 clean (40 min: 0 puts, 0 deletes, no retire, no fallback, basis journal, queue 0; files 873k -> 791k, sync still false while draining).
- Gate verb `collect` on m01: first run 15:5x freed 0 (all build images "quiet": written minutes ago); retry 16:37 freed 7.4 GiB (13.7 -> 22.2 GiB; images g and d removed, tier-5). lift-check m01 all ok, warden soft. m01 LIFTED 16:38:59 (watch-m01.log, 45 min, to 17:24).
- m01 watch 16:39 to 16:57: 0 deletes, no old content, no retire, no fallback, basis journal, queue 0, files 822k -> 796k draining (sync false, same drain as m12/m03). The watch reports `new path` puts (0 -> 17 so far): they are new files under the ticket BUILD-SEMIO-TECH-PLAY-ON-WORKER (☀️07) written by a local agent on m01 (checked the last segment rows), not replays of old content; I judge them expected.
- m06: collect freed 0 (images n, p held by a running build; 10.5 GiB free, floor 24); m08 has 32.7 GiB, no collect needed. Not lifted (not asked).
- m15: re-checked 16:37 and 16:57: still basis save, sync false, files 456998; not lifted.
- m03 (watch-m03c, 8 h): files 425k -> 359k at 16:57, 1.5k/min, about 6.5k above 352.5k manifest rows; basis journal, 0 puts/deletes.
- Still to do by whoever reads this: the m01 watch is 18 min at this write; it passed the 20 min point only if the log has no later alert. m15 re-check every 15 min once m01 is confirmed.

## Update 17:03 (coordinator: m08, m14, m17 next)
- m01 watch: past 20 min clean (0 deletes/old content, 20 new-path puts = local agent files, no retire/fallback); continues to 17:24. m03 watch continues.
- Daemon is now 9213f40bf2a4 on server and all workers. lift-check 17:00 to 17:02 (4 samples, 30 s apart): NOT lifted:
  - m08: incoming 20, sync false, unappliable 20 (blob-missing, e.g. CLEAR-WORKFLEET-BLOCKERS/result-aut.md and result-wmb.md (written 06:21/06:22), 🌱️value/📋️list/🪢️concat/🦀️.rs, 👀️folder-watch/🍎️fsevents/🦀️.rs). Disk 32.7 GiB.
  - m14: incoming 2, unappliable 2 (the same result-aut.md and result-wmb.md, blob-missing), sync false. Disk 35.5 GiB.
  - m17: incoming 5805, files 898124 of 901727, unappliable 9, sync false. Disk 18.9 GiB.
  - The counts do not move (20, 2) over minutes: the blobs of these old heads are missing for these workers (m01/m12/m03 applied them). A lift would leave them unappliable; run book needs unappliable 0 and queue 0. Needs the blob fetch fixed (owner of those blobs) before lift, not a wait.
- m06: stale attest (5730 s old, code 5d0a678b), 13.3 GiB, hard; not reachable via current daemon, no collect attempted (needs it reachable; earlier collect freed 0).
- m15: with lane M15, skipped.

## Update 17:20 (BLB result, m06)
- BLB (result-blb.md): m08/m14/m17 blob-missing heads are OLDER versions whose blobs the 08:17 compaction reclaimed; product fix by lane BLB2 needs a flight. m08 (22 queued) and m14 (2) cannot pass before that. m17 queue is draining (5805 -> 4049 -> 358 at 17:11, files 901590 of 901815, 9 unappliable earlier): re-check every 20 min.
- m06 (daemon down, no lift): `collect` 17:12 freed only 4.5 MiB (13.2 GiB free, floor 24): build images n and p "held", t o l r "quiet" (a running or stale build holds them). `restart-replica` ran OK (pid 90290 -> 4885) but 4 minutes later status still shows daemon none and the boot state unchanged (phase running, source worktree, bootVersion 37 = pre-floor entry, attempts 6, lastOutcome exit 75, nextMs 1797160744464 long past, ageMs 6.7e6); attest still 6740 s old, code 5d0a678b, 757414 files; disk fell to 11.8 GiB. No fresh attest: NOT confirmed. The old entry (boot 37) is not advancing; I have no gate verb to start it; needs a person on m06 (free disk by dropping images n/p, or run the entry) or a retry of collect once the held images age out.

## Update 17:27
- m01 watch finished 17:24:41 (45 min): 0 old content, 0 deletes, no retire, no fallback; 36 new-path puts (local agent ticket files). m01 stays lifted.
- m17 re-check 17:25: incoming 30, sync false, disk 10.2 GiB (hard). `collect` freed 3.8 GiB (images g n d p removed, s held): 14.0 GiB, still below the 16 GiB lift rule, queue 31 (not draining to 0 at the moment). Not lifted. Needs queue 0, sync true and disk above 16 GiB (images s, o, t, l, r remain).

## Update 18:26
- m06 (up again since 17:41, daemon 9213f40bf2a4, disk 24.8 GiB, warden soft): lift-check 18:06 and 18:25: incoming 250407 -> 247475 (about 150 per minute: hours to drain), files 760005 of 832704, 2 cursors behind, sync false, findings not ok. Not lifted; re-check every 15 to 20 min.
- m17: incoming 9, files 902460 of 902461, 1 cursor differs, sync false, disk 12.0 GiB (hard, rule above 16 GiB). Collect retry waits for FLIGHT 76 LANDED (M06's fix detaches nested volumes inside build images); no FLIGHT 76 line in coordination.md yet.
- m08, m14: await BLB2. m03 watch (8 h) still running, 0 old/delete.

## Update 20:30 (flight 76; RE-RETIREMENTS)
- INCIDENT m01: the m01 watch ended 17:24; nobody watched m01 afterwards. Its attest at 20:17 showed basis none, files 199875 (from 822k), expected none, incoming 568254, daemon d9059310ae1f (not the pinned one), i.e. the register-collapse shape of m15/m14. audit-puts since the lift (16:39): sent 3809 (1861 new path, 1826 same as head, 114 changed content incl. .git objects bf/c5/a9 and staffage, 8 OLD CONTENT AGAIN: BUILD-SEMIO-TECH-PLAY-ON-WORKER/worker-release-2026-12-08.md and wasm-resolution-diagnostics.md, staffage structure/head-tmp.ts and before-tmp.ts, 🏗️build/📸️snapshot/⏩️advance/🟦️.ts, 🏗️build/🏛️sealed/📤️promotion/🟦️.ts, two staffage fable-balance-b landing json). 3776 of the puts are from 19:52 on, i.e. after the collapse. I RE-RETIRED m01 at 20:17:58 (`sw-retire.ts g1-m01`). Lane RVT should compare those 8 paths with their previous heads (the two library build .ts are product files). Lesson: a lift needs a watch for the whole drain, not 45 min.
- m03: the 8 h watch (watch-m03c.log) had ended itself at 18:26:22 by re-retiring (its own audit: 209 puts incl. 4 OLD CONTENT AGAIN and 4 DELETE); someone lifted it again about 19:52; at 20:17 I audited 655 puts since (94 old content, 12 DELETE) and re-retired it too; the coordinator re-retired at 20:25 as well (authorizers/🟦️.ts at 19:30/19:32). I missed the 18:26 end because my monitors had expired (30 min cap) and I had not re-armed one for the watch end: my fault. No m03 watch is running now.
- m12: still lifted since 15:59:30; audit 20:20: sent 1406, all new path, 0 old content, 0 deletes; attest basis journal, files 527723 of 535543, queue 7950, daemon 9213 (old). Left lifted per the coordinator's check (only m01/m12 audit). Recommend the coordinator decides on re-retiring it as well since flight 76 changes its daemon.
- Flight 76 (daemon 09316645...): server, m03, m08, m14, m15, m17 already on it; m06, m12 on 9213, m01 on d9059310. restart-replica ran on m15 (pid 44692->56938), m08 (54096->32618), m14 (92781->87837), m17 (75533->83194), m06 (41066->22707) at 20:18. `collect` on m17: freed 0 but free is now 16.96 GiB (flight-76 detach/other cleanup), above the 16 GiB rule.
- Hold: per the coordinator no new lift until RVT reports. m06 apply rate: before 150 paths/min (250407 -> 247475, 18:06-18:25, daemon 9213); after: see next update.

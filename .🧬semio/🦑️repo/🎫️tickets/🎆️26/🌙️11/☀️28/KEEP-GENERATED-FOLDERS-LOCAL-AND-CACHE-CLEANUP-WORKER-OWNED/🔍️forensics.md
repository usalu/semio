# Forensics: who deleted the `🗑️generated` folders on 2026-11-28

## Verdict

The coordinator did not delete them, and neither did the replica daemon, the fleet worker, the warden or ticket tooling.
The folder of `GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS` was removed at **2026-11-28 09:48:49 CET (08:48:49Z)**
by the **idle ticket-output sweep of the build-agent sidecar** (`createTicketGeneratedSweepV1`, module
`📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🧹️ticket-generated`, added 2026-11-27 02:00). It ran on this Mac, inside the
`ready` supervisor, as a background task without any link to tickets, leases or processes.

## Evidence

1. Sidecar log `.cache/f/sidecars/build-agent.log` (the sweep reports to the sidecar log):

   ```
   2026-11-28T08:48:49.074Z Removed idle ticket output .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🗑️generated: 2814 files, 302.4 MiB, untouched for 2 h (the volume has 29.85 GiB free).
   ```

   It is the only removal of that day. Four more removals of the same sweep stand at 2026-11-27T01:05:35Z (`PUZZLE-3D-END-TO-END`,
   `SHOOTING-PLUGIN-END-TO-END`, `GET-MIT-BESTAND-DEMONSTRATOR-RUNNING-END-TO-END`, `PERFECT-HANDCRAFTED-3D-MODELS-PER-SCALE-AND-MODE-FOR-EVERY-STAFFAGE`;
   the last one after only 9 h idle). `build-agent.log.1` holds none. The older removals of other tickets of 11/* have no other trace in any log I could read,
   so I cannot attribute them with the same certainty; only this sweep, the explicit `repo clean`/`repo ticket purge` verbs and nothing else in the code base delete such folders.
2. Timing: `ready ended with status 137, starting again` at 08:46:42Z (the launcher killed the supervisor that had written nothing for 95 s), the new supervisor
   started at 08:46:44Z, and the sweep is scheduled `firstDelayMilliseconds` = 120 s after the start of the supervisor: 08:48:44Z + the walk = 08:48:49Z. Every restart of `ready`
   (about every 10 to 15 minutes that morning, status 137 each time) runs a fresh first sweep.
3. Why the folder qualified: policy `idleMilliseconds` 24 h, `pressureIdleMilliseconds` 2 h, applied while the volume has less than `max(32 GiB, 3 %)` free. The Mac had 29.85 GiB, so the
   2 h limit applied. The lanes of the staffage ticket wrote their output logs rarely (one vitest shard runs for up to 90 minutes), so the newest entry was older than 2 h.
   The docstring of the sweep says it outright: "An open ticket is not spared". The sweep never read `🎫️ticket.json` (status `open`), never looked for a process that holds a file
   or has the ticket folder in its command line, and wrote nothing but one line into a sidecar log.
4. The runner scripts ended because their folder was gone, not because they were killed. `final-lane.sh` and `verify.sh` keep all state below
   `<ticket>/🗑️generated/closing/…` (`mkdir "$F/$label.claim" 2>/dev/null || continue`, `> "$F/$label.log"`, `tee -a summary.txt`). After the removal every claim `mkdir` of
   `final-lane.sh` fails (its parent is gone), every shard is skipped by `continue`, the `for` loop runs out and the script exits with status 0 within seconds; in `verify.sh` every redirect
   `> "$F/$suite.log"` fails the same way and the loop ends. The waiter `while pgrep …; do sleep 30; done; bash verify.sh 0 1` ended when the last lane ended. This is derived from the scripts
   and the removal time; I did not find a process-exit record for them (`log show` for 09:48:30–09:49:30 has nothing), so it is the consistent explanation, not a recorded one.
   The ticket folder mtime 11:49:12 is the new `🗑️generated` created after the incident.
5. Ruled out:
   - **Replica daemon**: `refusalOf` in `🔁️replica/🟦️.ts` refuses every incoming event for a path that `.gitignore` ignores (`ignored`); `.gitignore:20` ignores `🗑️generated` (`git check-ignore -v` confirms). The
     journal `~/Library/Caches/semio/repo/*/journal/*.log` is the resident file-watch journal; it excludes `.🧬semio/🦑️repo/🎫️tickets` (`exclude.rooted` in `state.json`) and records nothing of the folders.
   - **Warden**: `warden.log` and `alarms.jsonl` of 2026-11-28 list only suspends/cancels of `vitest-worker`, `granted` and `remote-unit` pids (05:09, 09:15–09:53, none for bash runners) and never delete files.
     The cancels of vitest workers end single shards, not the loops.
   - **Fleet worker** (`boot.mjs run`, pid 803) and the repo service: no deletion code path touches tickets; `log show` for 09:48:30–09:49:30 with the process names and `generated` found nothing.
   - **Disk recovery** (`🧹️disk-recovery`): its writers (replica store, image slack, bounds, native shards) never name ticket folders.
   - **Ticket tooling**: `repo ticket purge` (`purge_closed_ticket_generated_output`, Rust) only touches closed tickets with a 10-minute live-writer window and only when a developer starts it;
     `ticket_close` removes nothing of other tickets.
   - `repo clean` (`workspace-cleanup`) already protects open tickets and cargo leases (`cleanTicketManifestIsClosed`, `generatedOutputHasLiveLease`); the sidecar sweep was the one deleter that did not.

## Side findings

- `.gitignore` lines 20 and 21 name both spellings (`🗑️generated` and `🗑generated`), so the replica was shielded in practice. That was the only protection, though: nothing in the boundary code named these folders. The new boundary
  policy (`localOnly`) keeps them local even if the lines are lost, and keeps `.cache/f` sealed.
- Only the sweep, `repo clean` (`workspace-cleanup`, protects open tickets and cargo leases) and the explicit `repo ticket purge` verb (Rust, closed tickets, 10-minute live-writer window) delete such folders. The sweep alone ignored the
  ticket status and live processes.
- `ready` was ended with status 137 about every 5.5 minutes on 2026-11-28 (110 times since 2026-11-27: "wrote nothing for 90 s (3 missed beats)", e.g. 08:41:02Z, 08:46:42Z, 08:52:17Z, 08:57..., regular spacing 335-340 s); each restart runs a
  fresh first sweep two minutes later, and a worker that was in flight (`worker started … / finished … completed 0` at the same second) is cut. The cause of the silence is not established (see `🩺️liveness.md`).

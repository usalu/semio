# 🛰️ The relay of the hub does not start (31 December, 16:59; read only, nothing changed)

**CORRECTION, 19:25. The relay runs again since 17:35:08** (one process, 1 h 47 min old at 19:22), from the sealed copy f019b2f07111 of 17:34:41, which holds the cure `materialise-has-both-halves` (live 17:17:31). Live's own text still fails at the self-check; that is unchanged and wanted. My watch of 17:17 to 17:27 ended eight minutes too early, and I then said "it does not stay up".

**What it does since:** it builds the full archive for new Macs, `v1/bootstrap/worktree-….tar`: 460,862 files, 17.3 GB. Begun 17:37 (its journal time), staged as `v1/tmp/g1-server-bootstrap-….tar` from 18:00:24, done 18:57:51, listed 19:02:10. By the topology it does so every 60 minutes (`bootstrapMinutes`), and one pass took 85.
- **This is the 20 GiB that vanished on the hub between 17:47 and 18:34** (time and size fit; inferred).
- **It is a candidate for the hub's load:** 9.9 at 16:53, 60 to 78 from 17:42 to 19:09, 40 at 19:18; but 57 again at 19:22 without it. So not the only cause.
- **Who needs it:** a Mac that joins anew. Nothing else that I found.

## What I wrote at 16:59 (overtaken where the correction says so)

**Answer.** Since 16:31:48 the service `tech.semio.fleet.relay` on the hub fails at every start, about every 30 seconds (47 times by 16:58). Cause: live's `🔁️replica/🟦️.ts` imports `recordedContentsV1`, which live's `🛬️materialise/🟦️.ts` lacks (version of g1-m01, 10:08:15). The cure is one file and is built: `materialise-has-both-halves-stage` (598487f6…, of change-sets, fits live).

## What it hits (measured unless said otherwise)

- **The relay:** no code starts, neither live's nor one of the five sealed copies in `.cache/f/k` that name themselves in the log. Until 16:31:48 it ran from an older sealed copy (dae6863e9209); the memory guard ended it (1,989 MB, "runs without a capacity grant"), and that copy is gone.
- **Loss today: none seen.** Its partners g2 to g5 are empty local folders of 11 November.
- **The sync itself: not hit.** On the hub it runs as the native program (`state.json`: native true), and its boot program looks for that first. No machine has started its sync since 10:08.
- **The reserve in TypeScript is hit** on every machine with live's text: `repo replica …` commands from the worktree and the fallback when the native program does not start. On the hub `last-good` is of 11 December. Not looked at on the Macs.

## Proof of the cure

In a protected copy with real files: `🔁️replica/🟦️.ts`, `⌨️command`, `🛰️relay` load with the stage (191, 12, 3 exports); on live all three fail. The official run said "no" because the copy there loads live's file through a link ("a loaded file is live's"), not because of a red case.

## Second fault: permanent helpers without a booking of their own

- The memory guard books every permanent helper without a grant as `unadmitted-run`, reserved 1,024 MB (`unadmittedNeedMinimumMegabytes`), and cancels it when the host is tight. Its log names the relay 199 times.
- On the hub the long row is `worker-status serve` (process 95458, 82 MB). That the rows on nine Macs are the same service is inferred.
- **The 1,024 MB do not block work:** admission subtracts the booked figure, 144 to 222 MB per machine (`hostChargeViewV1`, `publishedGrantsV1`).
- Right cure: relay and worker-status take a small booking of their own at start.

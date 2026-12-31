# 🩹️ What the fleet mends by itself, and what it cannot yet

30 December 2026, 18:25. Rule of the user (17:48): nobody is asked to do anything at another Mac. "Measured" comes from the healers' public record (`healer-effect.py 48`), the machines' own answers or `ready-flaps.py`; "inferred" is marked.

## What it does today, last 48 hours (measured)

| Repair | Tried | Worked | Remark |
|---|---|---|---|
| resume paused programs (`self-resume`) | 190 | 190 | 88 of them on the hub |
| end ended or orphaned processes | 116 | 116 | |
| restart the readiness role | 60 | 58 | 27 on g1-m01, where readiness is switched off on purpose: no use |
| free disk (`collect-disk`) | 601 | 61 reached the goal | 541 "failed": still below 24 GiB afterwards; some freed several GiB, many nothing |
| restart the sync | 260 | 4 | 256 failures, all on g1-m05 |
| restart over the direct way | 195 | 195 said "done" | only m04, m05, m13; none of them came back, so "done" means "sent" |
| wake | 243 | 243 said "done" | only m04 and m13; neither came back |
| call an operator (`escalate`) | 372 | 0 | m04, m05, m13 |

## What it cannot do without a person, and the way around

| # | Case | Why not | Way without anybody at the machine | State |
|---|---|---|---|---|
| 1 | A worker is "not ready" for about half a minute to 91 s after every restart of its readiness role (five windows seen whole between 18:12 and 18:15) | the new process does not use what the old one had proven | carry the last proof over, with an age limit | being built: `restart-keeps-its-proof-stage` |
| 2 | Reports late by up to 787 s, so healers restart healthy syncs | each sync read 2,798 names in the store before it reported | dead copies moved aside at 17:50; longest delay in a sample of 1.7 minutes at 18:10: 69 s | code cure being built, HELD (Rust, sync) |
| 3 | A healer restarts a sync that works, or one that is off on purpose (m06 at 17:16; m05 again and again) | it judges by late reports and does not know deliberate switches | `late-reports-are-no-standstill-stage`, `healer-looks-again-stage`; still to write: no restart when the machine answers `sync.enabled=false, intent=deliberate` | HELD: healer, the user's yes |
| 4 | Disk collections repeated every hour without effect | no pause after an empty one | `healer-collect-pause-stage` | HELD: healer, the user's yes |
| 5 | Files that exist on one machine only: above 1 MB, set-aside folders, `~/semio-g1-m02-setup` on m02 | the mesh reads only small files inside the checkout | fleet operation `files read`; asked for the setup folder too | with remote-cache-exec |
| 6 | `fseventsd` grows to many GB | restarting it needs an administrator | remove causes; a machine above 4 GB takes no work; the permission belongs into the setup of new Macs | with lean-builds (`proposal-file-event-service-heals-itself.md`) |
| 7 | macOS may ask for a permission after a new program is installed (the hold on `native`) | only a click at the machine grants it | the same signature for every release, so that one grant lasts (inferred, not tested) | open, before a release |
| 8 | m04: `Permission denied (publickey)` | our key is not accepted there | none; the lock is not to be bypassed | user |
| 9 | m13: does not answer; m09: never joined; m19: retired | off or unreachable; wake had no effect in 114 tries on m13 | none | user |
| 10 | m01: `SEMIO_READY=off`; m12: sync off | the user's switches | none; the fleet leaves them alone | user |
| 11 | m08 withholds itself while `native` is held | it runs its own unsent `ready/🟦️.ts` | bring its text in first (change-sets) | open |
| 12 | A new mesh number does not reach a machine whose helper started with an older one | only the machine's own helper installs it; the only remote way to a new helper, `restart-replica`, restarts the sync too (forbidden with unsent work) | a remote verb `provision`: installs the program, restarts nothing (the call itself tried in a scratch folder, `mesh-42-rollout-2026-12-30.md`) | not built |

## g1-m05 in detail (measured, its own answer at 18:14)

Windows. Its sync is off on purpose since about 22 December (`enabled: false, intent: deliberate`). The start program tries all the same and ends with exit 70: `Export named 'sealedFileV1' not found in module …/🛡️resilience/🟦️.ts`. The likely reason is a change that arrived only in half (inferred). Phase `exhausted`, a reset is pending (`rebaseline: true`). A restart cannot help while that file is as it is, and the sync that would bring the rest is off. Not touched: it has unsent changes.

## Order of the held parts, when the user allows them

1. `late-reports-are-no-standstill` and `healer-looks-again` together (they stop harm), with the rule for deliberate switches.
2. `healer-collect-pause`.
3. The sync's cure for late reports, with the next sync program.

## g1-m02's setup folder and the clean-up rule (18:45)

- The rule spares a folder that contains `.git`, also an empty one: number 39, `🧽️reclaim/🟨️.mjs`, sha256 237d6f91…, lines 202 and 203. It acts below 24 GiB free after 3 quiet days.
- m02's checkout holds number 41 without the rule since 30 December, 05:23. That 41 is also installed is inferred; no mesh verb gives the checksum.
- m02's start program has a sealed copy of its own and cleans up with it at a start of the sync. Its text is unknown. **So no restart of m02's sync until both checksums are known or the `.git` is there.**
- Gap of the fleet: no machine reports which mesh text it has installed and sealed. Proposed to remote-cache-exec: number and sha256 of both, no contents.

## The clean-up that harms: the workers' Rust cache (19:05)

- Measured: the emergency step `repository-partitions` removes the whole `.cache/b/r` on workers below 24 GiB free, ordered by healers about every hour. 12 times in the visible log ends of eight machines, 11.5 GiB (m18 7.6 GB on 30 December at 17:56).
- 13 of 15 workers have `r` without an image, m16 has none, only m21 is whole. `g` (graph) is missing on nine.
- By doctor's text a missing `rust` image refuses every read of the sealed graph (blocker g1-m18-1232). That this is the cause is inferred.
- Cure: lean-builds' change, joined into the held `mesh-42-stage`.
- **The hub: `.cache/b/p` and `.cache/b/r` look damaged and are in use** (cache server; compiler output). Not to be moved or made anew while that is so. Plan for `r`: `rust-partition-plan.md` (lean-builds).

**Correction, 19:25:** over 48 hours the emergency step took cache partitions 123 times on 14 workers, at most 422 GiB really free afterwards (all four partitions of the step, not Rust alone). The compile cost is NOT shown: around 42 losses 47,538 units were compiled in the two hours before and 51,929 after (+9 %, within the usual swings). Mesh 41 does not protect the hub's `r`. The strongest reason for number 42 is the shared cache in the hub's `p`.

## Two more gaps (30 December, 23:41)
- **A lost cache partition is not mounted again while remote work writes into its bare folder.** (The refusal in the worker is built by remote-cache-exec, later.) g1-m18: `.cache/b/d` (installed packages) lay unmounted from some time before 23:30; remote compile work wrote its blobs into the plain folder (last about 23:23), and at 23:30 the stage `dependencies` failed because it needs ten minutes without a write. Cure: the executor of remote work asks whether the partition is mounted and refuses with a reason instead of writing beside it; the stage closes the machine for remote work while it wants to mount. Open: what took the image away.
- **An old failure is shown as today's reason.** `why-not-ready g1-m18` named a compile error of 22 December (the log of a stage that has been held since). Cure: the age of a failure beside it, and never the failure of a held stage as the reason.
- **For later, to be read:** do our roles need a file watch of their own, or can they follow the sync's list of events, so that each worker has one watcher (question of the main session)?

## Two faults in the readiness itself (30 December, 23:46; read, no cure built yet)
- **A failed stage can give way without end while another stage is held.** The loop lets release builds and other work go before a retry, for 15 minutes to 2 hours at most (`readyYieldBoundedV1`). That limit needs a due time in the record. While a stage is held, `readyHeldV1` always writes none (`nextAttemptMs: null`), and `native` is held on every worker. So a failed `dependencies` has no limit any more. Cure: under a hold the record carries the due time of the stage whose missing need withholds something. **It is not what held g1-m18 back** (31 December, simulated on live code), see the next point.
- **"ready: true" means "at least one capability is proven".** That is on purpose, so that a worker can go on compiling. But these ask only for `ready`: the funding of plans (`🧮️plan-funding`), the choice of who builds a plan (`🏭️plan-producer`) and the herd rule (`🦬️herd`). The first two need `graph` (inferred from their purpose), and g1-m18 withholds exactly that. Cure: ask `readyOfferedOfV1(status)` for the capability needed; a person sees "ready in part: tools, cargo …" instead of "ready".
- **No stage runs while even one file waits to be written (31 December, 00:24).** `readyReplicaBacklogV1` holds every stage until the sync's queue is at 0. On a machine with a slow sync that can take hours: g1-m18 lost its packages, ran the repair once at 23:30 when the queue was at 0, failed, and has had files waiting since. Cure in work, `a-repair-does-not-wait-for-every-file-stage`: at most 10 minutes for a stage whose missing need withholds something; the record names what is waited for.
- **How g1-m18 got its packages back (31 December, 00:40):** not by its readiness role, which had no run since 23:30. A command on the machine asked for a path in the partition; by then nobody had written there for more than ten minutes, because the machine was closed for remote work since 23:41. The leftovers were moved to `.cache/b/d-stranded-1798674005655` (1,743 files, 0.6 GiB, nothing lost) and the partition was born anew, 187,244 files at 00:54. Which command it was the records do not say.

- **A full disk does not stop every new build (31 December, g1-m03, 5.1 to 1.5 GiB free while a build compiled about 270 units).** Read in the source on live, not tried:
  - A rule exists: a Cargo or wasm command waits while less than the hard mark is free (15 GiB or 6 %), `🧹️disk-watermark/🟦️.ts:226`.
  - Its ways out: no state published by the memory guard; the command itself gives up after 30 minutes and goes on to the next check; a command whose writes go into an image that is already allocated waits only below 4 GiB. The finer rule, which adds up what running builds still need, only warns (`💽️disk/🎟️booking`, `"waiting": "warn"`).
  - Which way the build on g1-m03 took is not known. It began at about 5 GiB, above the 4.
  - The sync HAS a floor (corrected 31 December, 03:45; I had written that there is none): a file from the store is written only while 2 GiB plus 1 % of the volume (at most 10 GiB in all) stay free, `🛑️apply-guard/🦀️.rs:28`. On a 256 GB Mac that is 4.28 GiB. Below it new files wait with the reason `no-room`; deletions go on. So a full disk does not break its checkout, it makes it old.
  - Measured on g1-m03, 03:41: 442 of 446 waiting files say `no-room`, at 4.2 GiB free. Whenever a build there ends and gives space back, a part gets in: so it had the files of 02:47 before those of 02:12.
  - **Rule to build:** below 5 GiB free no new compile starts on a worker, whatever way it takes; it waits and says why and what holds the space. What runs goes on. `fleet status` names a machine whose files wait for room, with the missing amount. Test: a build that asks at 4.9 GiB, one that runs while the space falls below, and one whose image is allocated but not yet filled.
- **Proof that `restart-keeps-its-proof` works (31 December, 00:07 to 01:47):** 14 machines watched through all landings of the night, up to ten new readiness roles on one machine (g1-m10), 0 seconds not ready on any. g1-m08 was not in the count: it was not ready at the start and runs an older text of its own.
- **A changed file arrives before the new file it loads (31 December, 02:17 to 02:38):**
  - `roles-say-their-memory` went live at 02:16:55 with the warden's `🟦️.ts` and one NEW schema file. On g1-m10 the changed file came first; its readiness role could not start (`Cannot find module`, 32 tries by 02:34). The new file came at 02:31:10, 14 minutes after the landing.
  - Then the next landing (`a-call-that-cannot-be-served…`, 02:21) stood there half: `Export named 'hostOutOfReachV1' not found`. So it needs no new file; two changed files that belong together are enough.
  - g1-m18: the same, not ready since 02:33:08. Both landings were put back on live at 02:28:31 and 02:29:03; the way back travels just as slowly.
  - Machines with an empty queue were not hit (10 of them). Hit were two of those with files waiting.
  - My own part: I moved the role list into a new file that same night to avoid the native STOP, and did not think of the order of arrival.
  - **Rule until the new sync program is there:** (1) New files that a running role loads land alone first; what uses them lands when no machine has them waiting. (2) Before a landing that touches the start of a role, look at the queues: a machine with files waiting can get it half.
  - **Cure to build:** a role whose start fails on a missing module or export while files wait goes on with the last sealed tools instead of the checkout, and says which file it lacks. Test: a checkout with the new `🟦️.ts` and without its schema.
- **`repo fleet collect --what=repository-partitions` can end a person's build (read 31 December, 03:52; never run for real by us):**
  - Below the critical floor (the smaller of 4 GiB and 2 % of the volume, so 4 GiB on a 256 GB Mac) the class ends repository processes (cargo, rustc, linkers, bun and test programs of the checkout) that hold a partition it wants: SIGTERM, after 5 s SIGKILL. `🕸️mesh/🚨️emergency/🟨️.mjs:187-219`. Agents, editors and terminals are spared.
  - Its help text says only "what no live process holds". That is true above 4 GiB. **To mend:** the help and the class text name it, the dry run says "would end process …" and "mounted, frees nothing before a restart". Today the dry run says neither.
  - So: not on a machine where somebody builds, whatever a dry run says.
- **g1-m03, 03:50 to 03:52, did our work disturb the person there? No sign of it.** We sent nothing. The Mac's own clean-up ran from 03:50:10 (worktree-cache, build-outputs, cache-images: 0.2 MB). The log tail names no ended process. The space came back (1.26 to 3.35 GiB) between 03:51:06 and 03:51:18, while the test was still booked; at 03:51:45 the test was gone from the bookings, the command still there; at 03:52:25 a new command had started. Whether the test passed or failed the records do not say.

# 🧭️ The second sync program: cause, gain, conditions, plan (1 January 2027, 06:30)

## In short
- **Skip the first build.** g1-m14 gets the second one.
- **Written and joined, not compiled yet:** six parts, 25 files. They protect unsent lines and take the jumps in memory away.
- **They do not solve the memory for good.** The resting size stays above 2 GB by my estimate. That needs a third build: the register in its compact form.
- **Goal: on g1-m14 early in the afternoon, on a second Mac in the evening,** if nothing big turns up.

## What holds the memory
**Measured.** Five Macs, 06:08 to 06:15, step of the program beside its published size (`step-and-memory.py`); and a look into the process on the group server at 06:16 (`vmmap`, `footprint`).

| What | Size | How known |
|---|---|---|
| The register as 15.7 million small pieces, about eleven for each of 1.4 million rows | 2.4 GB in use on the hub | measured; the state takes 0.3 GB on disk |
| Large blocks that are freed but kept by macOS | 0.55 GB on the hub | measured |
| Gaps between small pieces | 0.45 GB on the hub | measured |
| One save | 0.7 to 1.3 GB on top | measured: the rise begins with the save on g1-m07; by reading, the state lies there several times over |
| Reading the journals anew | about 1.2 GB on top on g1-m21, for over a minute | measured once; why it stays so long is open |

- **So the jumps have two causes,** the save and the reading, and macOS then keeps the freed blocks. That is why they stay for minutes.
- **The lowest value is the larger part:** 2.6 GB on m14, 3.0 to 3.2 on m07, m10, m18, m21.
- **Open:** g1-m18 grew by 1.1 GB within five minutes, without a save. Not explained.
- **Correction:** on 1 January, 01:08, I wrote that giving memory back would not help. It does, but only by a setting at the start of the program. The system call made for it does nothing on macOS 27.3.1 (tried).

## The six parts
| Part | What it does | Expected gain (estimates) |
|---|---|---|
| Own unsent lines never vanish | only a journal proves that a text was sent, also during a reset and in a change set | protection |
| Forgotten files | a failed sending keeps its waiting files | protection |
| Lean save | the state once instead of several times | jump from about 1.2 to about 0.4 GB |
| Freed blocks go back at once | the program starts itself once with `MallocLargeCache=0` | about 0.5 GB |
| Old deletions of git objects | older than 14 days leave the register | 0.28 GB now, about 0.38 later |
| One look at the heads | instead of 23 files, four times a second | about 22,000 questions a minute become about 300; the goal of 200 is not reached with g1-m09 asked singly |

**Together, estimated:** highest from about 4.5 to about 3 GB, lowest from about 3 to about 2.3 GB.

## Point 0, what is new to know
- The first build already joins in spite of a copy in the store. Two holes were left: a reset from outside (healer, boot stage), and change sets, where a copy still counted as sent. Both are closed in the text.
- **A decision is turned round with it:** two tests demanded that an ordered reset sets unsent older text back. They now demand that it stays. Price: old broken leftovers stay as well, until somebody decides.
- A Mac that joins for the first time with an old checkout still takes the shared version over its files. They lie in `lost/`.
- Not in this build: the message to the author's agent, and one command "mine, theirs, joined". A command with "mine" and "theirs" exists in the text; to be looked at.

## Before a Mac may take the program
| | Condition |
|---|---|
| 1 | No open reset (g1-m08, g1-m12 are out until looked at) |
| 2 | A fresh list of its unsent files from the Mac itself, all secured |
| 3 | The healer paused for it |
| 4 | No standing order of the boot stage |
| 5 | The way back tried on a copy of its state, old program over new state |
| 6 | Nobody else gets the program by itself: the store offers a published program to every Mac, so it goes by hand, one Mac at a time |

**Order, proposed:** g1-m14 (no unsent work known). Second: g1-m10 (4.2 GB, no own text found in tonight's looks, tool up to date). Then m18, m07, m16, m21, m15. Receive-only and paused Macs last.

## A trial with real data: g1-m08's open reset
worker-readiness counted (1 January, 06:25; a lower bound): **1,458 own files no journal knows are older than the reset of 28 December, 00:33:49.** 977 have another version in the fleet and would be replaced, 481 have none and would be removed; 2,015 are newer and stay. All 1,458 are secured. List: `g1-m08-in-danger-at-the-end-of-the-reset.tsv` in its ticket folder.
- **Trial before any Mac gets the program:** a scratch machine with these texts and times, the marker of the reset, and the heads of the fleet. Old program: shows the loss. New program: 0 of 1,458 replaced whole, 0 of 481 removed; what does not exclude each other is joined.
- **What is sent when the reset ends** has to be counted in the same trial: these files are four days old and must not go over newer ones of others.

## Timed plan (my estimates; compiling depends on remote-exec)
| Time | Step |
|---|---|
| 06:30 to 08:00 | compile with tests, mend what does not compile |
| 08:00 to 10:00 | all tests, the new ones first |
| 10:00 to 10:30 | build the program (22 min on 31 December) |
| 10:30 to 12:30 | old and new side by side, way back on a copy of the hub's state, memory of both, replay of a day |
| 13:00 | your word; g1-m14 |
| until 16:00 | watch g1-m14: lines kept, memory, questions |
| 17:00 | your word; g1-m10 |

**What can upset it:** compile errors in a second round, a red old test, or a memory trial that shows less than hoped. Then I say so at once and leave the part out that is at fault.

## A quick help without a new program, for you to weigh
The setting for the freed blocks works by itself as soon as the sync is started with it: about 0.5 GB on the hub, not measured on other Macs. It needs a change in the start file of each Mac and a restart of the sync, so only where nothing unsent lies. I would wait for the new program, except if a Mac is in real need.

## g1-m10's full list (worker-readiness, 1 January): in line after g1-m22's, no time named
- **Covers** every folder except `.git`, `.cache`, `node_modules`, `target`, `🗑️generated`. Contents are read where live lacks the file, the size differs, or it was written there after live's copy.
- **Only counted, not read:** files of the same size but older than live's copy. If the program's first-start list shows more, look there first. Above 1 MiB: name and size only. Key-like names: not read.
- The 235 readable texts of the 804 sweep orders are secured in `~/.local/share/semio/sweep-orders-secured/<Mac>/<sum>`.

## One trial more for the new program (from 1 January, 06:57)
`lock-join-trial-3.py` (a Mac that is unsealed): with today's program 4 of 4 own texts replaced; with the new one 0 may be.
**First start on m03, m06, m17, m20, m02, m12, m22:** they become sealed and may send again. The first-start list must hold all old unsent files back; that is the condition for these seven.

## What makes a running sync restart itself (corrected 07:23; `🏃️daemon/🔄️update`, `🛡️fleet`, `🚦️canary`)
1. It sums the code it watches. New sum: it waits its turn ("g1-server goes first in … s"); each further change starts the wait anew.
2. At its turn it needs a native program built from exactly that code: from the store (`v1/bootstrap/code`), or built by itself if `entry/native/build.json` exists. Without one it goes on waiting. So changes of text alone restart nobody (m14, m16, m21, m10, m07 ran on through 10 to 16).
3. With one: self-check, then restart, the hub first, the others after it.
**For the second program this is the whole danger:** the moment its build is sealed into the store, all nine follow by themselves. By hand, one Mac at a time, means: NOT into the store. To be tried: does a program laid by hand on one Mac seal and publish itself there after some minutes (`seal_after` 60 s, `publish_after` 600 s)? If so, that must be off before the first Mac.
Not known: a `build.json` on one of the eight (asked worker-readiness).

## How the program gets to ONE Mac and not to all (read 08:45, to be tried)
- **It needs a sealed copy in the store,** or it only receives (`sealed_only`, `native::sealed` asks for the sum of the program).
- **Another Mac takes a copy only under the name its own source yields** (`🔄️update` → `native::fetch(digest)`; digest = `native_digest` of its tree). So: the source of the second build must not land before all are to follow; that landing is the switch. By hand, `repo.digest` on the first Mac holds the sum of the program, never of the source.
- **To be tried:** `program-trial.py` rows 8 (nobody takes it) and 9 (the one with the source does); whether `upgrade_from_store` (every 5 min, `v1/native`) sets the first Mac back to the old release.

## New files that never left (live-is-whole, 1 January, 08:55; at least 316)
g1-m21 169, m15 74, m10 36, m07 22, m01 15, m16 0, m18 0; m14 not known. Page `new-files-that-never-leave-2027-01-01.md` in LIVE-IS-WHOLE. Check at the first start on g1-m10: its first-start list holds all 36. They stay held until written again; "send these" comes with the third build.

## The sealed copy for the first Mac: conditions (10:14)
- `copy-in-the-store.py` text 863870f1f41472a7… (`lay` and `away` as tried by worker-readiness in 545cc438…, eight cases; `watch` extended 10:18, look asked for). ANY CHANGE: worker-readiness looks at it again before use.
- Laid only on the coordinating session's "now" with the sum, at most 30 minutes before the change; whole and there is checked right before. `guard` runs detached.
- The healer pause on the first Mac stands BEFORE the laying: after an alarm the Mac has lost its copy and its sum is unknown to the healers.
- Alarm (another Mac names the sum), ORDER of the coordinating session, 1 January: copy away at once (`--alarm`) and again for two hours; worker-readiness switches off the sync of the first Mac AND of every other Mac that names the sum, without asking; then a line to the coordinating session. Nobody starts a sync again without its word. Second person: worker-readiness, `away <sum> --alarm`, if the guard has not acted within a minute; without the word after 45 minutes if the first Mac does not run it and I do not answer.
- If g1-m10 is first: tell worker-readiness early (its full list is not begun; its healer pause ends 15:29).
- Still to be shown: list of all readers, hand-tool trial, memory, vanished copy, copy arriving while the three programs run.
- Readers: `readers-of-sealed-copies.md`, 22 of them; ONE can run the copy by itself: the boot program of a Mac with no `native/repo`, no hold, script daemon. Before laying: every reporting Mac runs its own native program, g1-m19 and g1-m09 silent, no Mac set up or repaired in the half hour.
- Pin: a first Mac that finds no copy lays and PINS its own ten minutes after its start; with a copy there it does not (read; `vanish-trial.py` row 0). In an alarm its sync goes off within ten minutes.
- Landings: `sealed-programs.py` stops each one while the copy lies there. Proposal: none in that half hour. Watches `daemon-digest-watch.py` and `no-program-in-the-store.py` end on it and are started again afterwards.
- worker-readiness, 10:2x: tool text 863870f1… accepted; a copy named by any attestation stays whatever its age (earlier "30 minutes" withdrawn). None of its programs sets up, repairs or gives programs in the half hour. Healer pauses must REACH BEYOND the half hour (the silent Macs' end 15:13, g1-m10's 15:29, g1-m14 has none): check every end before asking for "now".
- On the shared page for the half hour (coordinating session): nobody runs `repo tools setup` or an install on any Mac; no landing.
- Pauses read 10:20: m04 m05 m09 m13 m19 until 15:13:14; the sixteen others until 15:29:13; g1-m14 none. Without renewal the copy must lie there by 13:43. Renewal: the coordinating session and the user. Right before laying: `python3 healer-pause.py show` (worker-readiness' folder, only reads).
- List for a first start of g1-m10: live-is-whole's ticket folder, `new-files-left-behind-2027-01-01-0855.json` and the later ones of that name. Deletions: hour counts from the minute g1-m01 has neither old folder (live-is-whole writes it; at 10:21 the seven others were clean).
- ACCEPTED by the coordinating session (10:2x): every reporting Mac on its own program right before; m19 m09 m13 m12 m04 m05 silent or watched (`watch --quiet=g1-m19,g1-m09,g1-m13,g1-m04,g1-m05`); nobody sets up, repairs, installs; no landing, stop unchanged. It announces the half hour. No answer of the user = not today, and that is all right.
- Boot program version of the others, read 10:29 by worker-readiness with the mesh verb `status` (`result.bootVersion`): 57 on sixteen Macs, as on the hub; **58 on g1-m03, not on live**. A text that raises it is the one exception under which `adopt-code` takes native Macs too: g1-m03 (sync off) is not switched on before that text is looked at. Read once more right before the laying: 57 everywhere else.
- SHOWN 10:09 to 11:01 (`hand-tool-trial.py`, results in its scratch folder): no going back by itself over 43 minutes of release checks with the real holds file, control without the hold took the old program in 122 s; `back` killed at four points and with an unwritable switch: sync off or nothing changed, second `back` ends well, none of five old files left. 27 of 28 rows; the red one is an old wording in the trial. NOT tried: a real healer's round. The hold `native` must stay while the first Mac runs the new program. After `back` the sync stays off until looked at: the old program sends 5 of 5 old files once it is on.
- TO CLEAR after the landing: `~/.local/share/semio/trial-59-41` (3.9 GB). Yes of lean-builds 11:5x; `leankeep` inside perhaps fast-landings', asked. Remove links, never follow them; NOT the folder of the same name in lean-builds' ticket folder; make `box/home` and `box/tmp` anew if `entry-box.sh` is used again. Also `~/.local/share/semio/trial-takers-trial` is an EMPTY folder that only holds the second behaviour trial back: remove it before that trial.
- VANISHED COPY, first run 11:32 to 12:04 does NOT count for laying and pinning: the program ran outside an entry folder ("not managed") and then never lays or pins. It does count for: no own text replaced, no old work sent, unsealed after a restart without copy, sync off loses nothing. Anew with an installed program since 12:0x.
- COMPACTION stays held while the second program runs (item 14 of the third build's list); the lock in the store ends by itself on 4 January 2027, 22:00: told to the coordinating session 12:31.
- VANISHED COPY, 7 of 7 (12:04 to 12:52, installed program): copy beforehand = sends at once, no pin; taken away while running = goes on, lays and pins nothing; restart without copy = unsealed; off = nothing lost; on again = lays and PINS its own after 602 s, sends from 610 s. In an alarm: no restart; sync off.

## Still missing before "now" (1 January, 12:57)
To show: (1) memory, with the longest silence while loading; (2) the copy arriving while the three programs run (since 12:52); (3) laying with the copy there beforehand (`hand-tool-trial.py --part=sealed`); (4) going back over a large real state (after memory); (5) the rest of the comparison (100 files, and 100 on the list).
Text 87d9a5ea… of the tool seen by worker-readiness 13:0x. Full list: `secure-unsent.py` of worker-readiness meets the condition (all names, sizes, times; every text no journal has, below 1 MiB, on the hub); once more right before the laying and after 12 minutes and an hour.
On the day: (6) the user's yes: first Mac, healer pause there, pauses of the others renewed beyond the half hour; (7) today's full, secured list of that Mac; (8) every reporting Mac on its own program, the silent ones watched, boot version 57 but for g1-m03; (9) nobody writes on that Mac for an hour; (10) the shared page: no landing, no install; (11) copy whole right before; (12) worker-readiness has seen the last text of `copy-in-the-store.py`.

## Timetable of the change (L = the person types `lay`), 1 January, 13:35
- L-40: pauses read (`healer-pause.py show`), every end beyond L+90; user's yes for the Mac; person at the Mac, nobody writes there from now on.
- L-30: line to worker-readiness: "before" (names, sizes, times of all files; 13 to 16 minutes) and every new unsent text secured. Shared page: no landing, no install (coordinating session).
- L-12: "before" is through. All reporting Macs on their own program, boot version 57 but for g1-m03, silent ones still silent. "Now" with the sum from the coordinating session.
- L-10: `copy-in-the-store.py lay`, then `guard` detached, line with the full sum and the minute to worker-readiness (`second-eye.py`). `look`: sound.
- L-5: the person types `check`; only ok lines, the sealed copy named.
- L: `lay`. L+2: `look` (sends at once). L+12: `look`, "after 1". L+60: `look`, "after 2", compared with "before".
- L+60: all well: guard ends, half hour lifted, page back. Alarm: sync off, copy away with `--alarm`, NO restart.
g1-m14 looked through whole 13:33: 462,622 files, 38 unsent new texts on the hub, 27 files above 1 MiB (all as on live), 105 ignored ones listed in `~/.local/share/semio/own-texts-record/g1-m14.not-secured.tsv`. g1-m10 runs.

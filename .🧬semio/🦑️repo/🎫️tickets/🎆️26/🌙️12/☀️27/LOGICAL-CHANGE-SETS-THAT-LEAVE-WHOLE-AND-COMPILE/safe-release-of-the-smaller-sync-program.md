# 🛟️ How the smaller sync program can reach the Macs safely

31 December 2026, 17:51. For the coordinating session. Nothing is installed, sealed or published. "Measured", "read" and "calculated" are kept apart. Builds on `one-machine-only.md`, `../EVERY-WORKER-READY-AND-SELF-HEALING/rollout-plan-sync-program.md` (29 December) and `round-3-reds-2026-12-30.md`.

## Recommendation
1. **Yes to the way, not yet to the program.** It has never run. Tonight it can get its check, its release build and its trial in a sealed-off folder. If all of that is green, **g1-m14 tomorrow, alone**.
2. **Then the Macs that send**, one at a time: g1-m21, m10, m18, m16, m15, m07. That is where people make new files, so that is where the gain is.
3. **The Macs that only receive come last**, and only after one more guard is written: old **deletions** (below).
4. **Memory needs a second program.** This one does not cure it.

## A further reason (18:06, worker-readiness, measured on g1-m03)
The installed program uploads all waiting files again in every round and sets no progress mark meanwhile. After 20 minutes it takes itself for stuck and ends itself; g1-m03 stopped sending that way at 17:33:58. The new text marks every file (line 524) and uploads after the checks. Read, not yet run. **Every Mac with many waiting files can fall silent the same way.**

## Correction: two reasons, not three
| Reason | Does this program cure it? |
|---|---|
| New files are held back, live tears | **Yes, that is its purpose** (written, not shown) |
| Private keys must not leave | **Yes** (written, not shown) |
| 3 GB of memory on every 16 GB Mac | **No.** See below |

**Memory, question 1.** Today's program builds a table from all journals when a waiting file needs its history, and drops it afterwards: 384 to 454 MB (calculated from 1.1 million real entries). The new one keeps a table of about 30 MB. So a peak shrinks by about 0.35 to 0.4 GB. The rest stays: the register of about 1.5 million paths is held twice as text, about 1.4 GB always, and each save adds about 1 GB for a moment (`sync-memory-2026-12-30.md`, calculated; hub measured at 2.7 GB). A process of the new program has never been measured. **Expect about 2 to 3 GB as today.**

**What would really help** (same page, calculated): saving the state straight from the tables, peak 1.0 to 1.3 GB lower, 150 to 250 lines; dropping old deletions of git objects, 0.37 GB lower for good, under 100 lines; one register instead of two, about 1 GB lower, but 1,500 lines and more at the heart of the sync. The first two are the second program. They must not delay the first one.

**Question 3, without a restart:** no; nothing in the running program gives this memory back on request, and a restart is forbidden on seven Macs because it can make them send.

## How it stays where we put it
There is no switch for the self-approval after 30 minutes. It is not needed: **only a published record can approve itself.** So:
1. Build from live **plus** our files, in a folder of its own. Never from plain live.
2. Seal it, **do not publish it**. Without the seal it neither sends nor receives.
3. Install by hand on one Mac: `stage-native --binary <file>`. It changes only that Mac's sync program.
4. The stage `next-binary-speed-and-keys` stays off live until the last Mac runs it. A sealed copy whose source equals live is taken by every Mac at once, the silent ones too.
5. Nobody runs the usual install of `repo` anywhere. It publishes the sync program as well.
6. `sealed-programs.py` before and after each step, `program-watch.py` all the time. **Any other Mac that changes its program: stop.**

The first two dangers have to be shown in the sealed-off trial: two old programs, the new one sealed beside them, nobody takes it.

## What must be true
**Before the first Mac (all of it):**
| | State at 17:51 |
|---|---|
| All crates of the sync checked | **green 18:07:25** on g1-m17, 76 s, exit 0, no error |
| Release build | **green 18:33:45** on g1-m17, 1,307 s, no error. The program itself did not come back (a carried build returns only `.wasm` today); remote-exec has a stage for it, then the build is repeated from the same source. The trial waits for the file |
| Its own tests and the long scenarios | **never run.** They wait for remote-exec's fence. They write and start sync programs, so not without it |
| Trial with two programs in a sealed-off folder: new files leave, old ones stay, nobody else takes the program, way back | prepared 18:24 (`program-trial.py`, ten rows with a control row; `trial-of-the-smaller-program.md`), not run |
| Memory of both on the real journals (`memory-pair-trial.py`) | prepared, not run. It shows whether the new one needs more; not the figure on a real Mac (2,000 files instead of 1.5 million paths) |
| How the command gets to the Mac | **Answered 18:06 by worker-readiness (read): only by a person at the screen of g1-m14.** No allowed way from afar exists, and none should be built. That person first looks for `native/build.json` (`ls ~/Library/Application\ Support/semio/fleet/entry/native`; if it is there: stop), runs the one command, and clicks if macOS asks |
| Healers paused for g1-m14 | works with today's live (measured on another Mac, 17:19 to 17:29). It does not stop the sync's own end after 20 minutes without progress |

**On each Mac that sends:**
- A new list of its unsent files, at most 30 minutes old, texts secured. The numbers below are from 30 December.
- 10 GiB of free disk and 3 GB of free memory; healers paused for this Mac; no `native/build.json`; the old program file kept beside it.
- `old-work-left.py freeze` before, `check` every minute afterwards. One old file that leaves: stop.

| Order | Mac | Unsent on 30 Dec (new / changed) | Free disk 17:50 | Remark |
|---|---|---|---|---|
| 1 | g1-m14 | none left | 37.6 GiB | calm; watch for an hour, then a night |
| 2 | g1-m21 | 35 / 10 | 106.4 | sends most new files, tears live most often |
| 3 | g1-m10 | 3 / 92, really more (108 in two folders) | 20.9 | list incomplete |
| 4 | g1-m18 | 26 / 7 | 20.4 | |
| 5 | g1-m16 | none left | 21.3 | runs another program (48ceffa6) |
| 6 | g1-m15 | 361 / 28 | 22.8 | energy: many files |
| 7 | g1-m07 | none left | **11.1** | disk first |

**On the Macs that only receive (m06, m11, m17, m20, and since 17:34 m03):**
- **The new program looks for its seal every minute. So they begin to send by themselves.** Their protection is the list the program writes at its first start: every file whose content nobody knows stays, until somebody changes it.
- **Gap 1, deletions (read today, 17:51).** The list holds files that exist. A file that is missing there goes past it and leaves as a deletion (`📮️publish/🦀️.rs`, branch `let Some(meta) = meta else`). A brake for large deletions exists, but a few dozen would pass. **To write: at the first start also note what the register knows and the disk no longer has, and hold it like the files.** With tests; not before these Macs without it. **Written 18:15:** `next-binary-old-deletions-stage` (058c5a98…, 7 files, also for git's own files), not compiled, not run, NEVER LAND; note `old-deletions-stage.md`.
- **Gap 2, arriving texts.** The rule whose text wins is unchanged. An arriving text can still set an unsent one aside, today and with the new program. So their texts must be secured first. State: m11 mostly (12 texts not with us), m03 running now, m06, m17, m20 not looked at today.
- **Two steps:** sync off, exchange, start; the program writes its list and sends nothing. Compare the list with ours. Only then sync on. That it writes the list with the sync off is read, not tried.
- **Way back:** never the old program with the sync on. First sync off, then compare.

**On m02, m08 and m22 in addition** (corrected 18:05: their sync is NOT switched off, by worker-readiness at 17:50; only g1-m12 is): an order for a reset lay there on 29 December (not looked at since). While it lies there nothing is sent; confirmed, it moves unsent files away. It has to go while no program runs. m08 needs a trial of its own, because it stood in the middle of a reset. **They come last.**

## Tonight and tomorrow
| | Step | Who |
|---|---|---|
| 1 | Check and release build on g1-m21, in this order; move them forward if the drawer is free | remote-exec |
| 2 | Fence for the long tests, then the tests | remote-exec, change-sets |
| 3 | Trial with two programs and the memory trial, with the built file, in the sealed-off folder on the hub | change-sets |
| 4 | Guard for old deletions, with tests, as a stage on top. **Not** in the first build: g1-m14 does not need it, and a new text would need a new check | change-sets |
| 5 | Fresh unsent list of g1-m14, m21 and m10 | change-sets |
| 6 | The way of the command to g1-m14, healer pause for it | worker-readiness |
| 7 | Word for g1-m14 | coordinating session |
| 8 | From the second Mac on: one after the other, 60 to 90 minutes each (estimate of 29 December, never done) | |

**If a test of step 2 or 3 is red, g1-m14 waits.** Until then the relief for single new files goes on (`late-new-land.py`).

## Who asks the hub 6,570 times a second? (question of the coordinating session, 17:54; read, nothing measured on a Mac)
- **Not the 480,000 files.** The working tree is on each Mac's own disk; the share holds the journals and contents.
- **What the sync asks:** each reading round looks once at `origins/<machine>/head.json` of every machine (`📒️journal/📖️read/🦀️.rs:35`, called at `:164` by `🔭️rounds/🦀️.rs:15`); 23 machines now. It opens a journal only when that small file names a new end. The pace is 250 ms at most, and the share is mounted so that an answer counts for one second (`🗺️topology/🟦️.ts:204`).
- **Corrected 18:14 with worker-readiness' measurement on the hub (`nfsstat -u`, 18:06 to 18:08):** calm g1-m14 asks 907 and 1,042 times a second, busy g1-m21 1,216 and 1,356. So the larger part is a fixed pace and not work. My first estimate (50 to 100 for the reading of the heads) and my second (repeated uploads are the larger part) were both wrong as the main explanation.
- **What fits a fixed pace:** the mount makes macOS ask the folder again for every name. Our own source has it measured: four heads looked at four times a second cost 65 to 79 requests a second (`🗺️topology/🟦️.ts:204`). For 23 machines that would be **about 370 to 450 a second for each Mac that looks at every head four times a second** (calculated; whether the installed program looks that often on each Mac is not measured). The other half is still unexplained: helpers in TypeScript, or commands.
- **What the new program changes:** the repeated uploads go away (question at line 819, upload at line 1103 of the stage). That helps Macs with many waiting files, not the fixed pace.
- **"One small thing that says I am at N" exists already:** the folder `heads`, whose file names carry the end of each journal; `read_flat_heads` (`:80`) needs one look for all machines. Today only the fleet check uses it (`🏃️daemon/🛡️fleet/🦀️.rs:45`), not the round. A small change in Rust, for the second program; by the calculation above it could save several hundred requests a second for each Mac.
- **TypeScript that can change today:** not known before the asker is. Next step without any Mac: read which helper of g1-m14 looks into the store at a fixed pace, and compare with the hub's count by kind of request.

## A stuck new file also holds changed ones (18:45, seen on g1-m15)
- `📐️geometry/🦀️.rs` was changed there at 18:17:30 and had not left by 18:42; live kept its text of 06:09. It names two new files that had not left either. The sync's rule holds a file whose module is missing (inferred for this case). Meanwhile `🧠️precompute/🦀️.rs`, which needs the new function, left at 18:23.
- **So the holding rule protects one file and tears the next.** The new program cures the root (new files leave). What it does not cure: files that need a held one still leave alone. That is what change sets are for.

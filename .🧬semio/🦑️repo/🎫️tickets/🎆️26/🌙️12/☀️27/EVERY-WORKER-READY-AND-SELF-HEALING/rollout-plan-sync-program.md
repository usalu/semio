# 🗺️ Bringing the new sync program to the machines: plan

> **30 December, 06:35: no machine is copied completely in the strict sense.** Left out are files over 1 MB, ticket folders, folders unchanged for 14 days and edits of equal size older than 72 hours; the newest edits may have gaps too (`young-copy.py`), `slow-copy.py` makes them again. The full looks stand. No reset, restart or healer change rests on a copy named here alone.

29 December 2026, 08:47. Belongs to the proposal `native-candidate-for-the-user.md` (change-sets). **Nothing is installed or prepared on any machine.** The program itself is not finished yet. Every machine needs a person who starts one command there; the first one also needs your yes.

## First of all: how it stays on ONE machine
**The command `repo` and the sync program are one file, and three things can give the new one to all machines at once, the silent ones included, without asking anybody** (change-sets, `one-machine-only.md`, 09:05, read in the source; the first was seen in scratch, the second never tried):
1. publishing it in the store;
2. landing its 71 source files on live while a sealed copy lies in the store;
3. the usual install of `repo` on the hub, once your two holds are released.

So: it is built in a scratch folder, sealed but NOT published, and put in place by hand on one machine; its source files stay off live until the last machine runs it; nobody runs the usual install of `repo` anywhere; your holds stay as they are. **Your holds stop the workers from taking a new command `repo` (read in the code). They do NOT stop the sync program: the programs that run today do not read them.** Seen for real on 28 December, 03:38: m18 approved a program by itself with your hold in force. A release cannot be bound to one machine; only installing by hand, without publishing, stays on one (`release-adoption.md`).
**Until the scratch trial has shown points 1 and 2, no machine starts.**
**"Nobody publishes" matters most from the first machine to the last:** before that, a record of the new program is asleep; once one machine runs it, any record of the same file approves itself after 30 minutes. Before each machine we check that the alarm on the store has been quiet. A guard against test copies that reach into the real store or the start program's folder (it happened on m11 on 26 December) is being built and should be live before the first machine.

## In short
- **An afternoon holds two machines:** the first and the second, 90 minutes each (estimate, no machine has done it yet). After that, about 45 minutes each, one after the other, never two at once: about four or five in an afternoon.
- **Order:** m14, m11, then m18, m20, m17, m15, m22, m01, m06, m03, then the healthy ones, m12, and last m02 and m08.
- **The main danger is the way back.** On a machine that could not send, every start of the OLD program can let its old work out at once. So on such a machine the new program starts for the first time with the sync switched OFF, and "stop" means: switch the sync off first, then think. Not: put the old file back at once.
- **Before the first machine:** the healers must be paused for the machine being changed. Otherwise another machine can restart or reset it in the middle of the change. That needs your yes as well; two ways are compared below.

## 1. Order, and what is known of each machine
Own work = files that lie only there or differ (code / tickets), table of change-sets, 08:45. "Copy" = time of the last complete look. Disk, memory from the machines' records, 08:44. Every machine has 16 GB; "sync" is what today's program holds of it.

| Nr | Machine | Why here | Own work | Copy, by | Over 1 MB, not copied | Free disk | Sync now |
|---|---|---|---|---|---|---|---|
| 1 | m14 | healthy, sends, calm, nobody seems to work there (56 own changes in 48 h) | none: 12 build leftovers, 38 logs and backups from before 24 Dec | 10:08, us | not listed | 37 GB | 2.2 GB |
| 2 | m11 | silent, few edits, 1 clash | 456 / 1,477 | 02:03, change-sets | 9 | 20 GB | 1.5 GB |
| 3 | m18 | stuck now, gains most; sends by itself | 365 / 2,195 | 05:23, us | not listed | 23 GB | 2.6 GB |
| 4 | m20 | silent, 7 clashes | 546 / 704 | 01:52, change-sets | 10 | 16 GB | 2.7 GB |
| 5 | m17 | silent, 13 clashes | 1,047 / 1,241 | 05:49, change-sets | 10 | 28 GB | 2.2 GB |
| 6 | m15 | silent, 6 clashes | 1,764 / 522 | 02:01, change-sets | 11 | 22 GB | 1.8 GB |
| 7 | m22 | silent; **carries the order for a reset** | 140 / 2,775 | 05:16, change-sets | not listed | 33 GB | 2.9 GB |
| 8 | m01 | silent, 40 clashes | 2,139 / 2,007 | 07:01, us | 16 | 16 GB | not known |
| 9 | m06 | silent, 23 clashes, still written to | 2,023 / 4,553 | 06:02, us | 5 | 16 GB | 2.0 GB |
| 10 | m03 | silent, much new work, least disk | 2,624 / 3,427 | 06:26, change-sets | 35 | 12 GB | 1.7 GB |
| 11 to 14 | m07, m10, m21, m16 | healthy, so no hurry; m16 last, it runs another program version | none known | not looked at | ? | 24, 29, 78, 37 GB | 2.3, 3.1, 2.9, 4.2 GB |
| 15 | m12 | sync switched off, reset ordered, 566 clashes, no released program | 3,062 / 5,230 | 08:09, us | 19 | 18 GB | not known |
| 16 | m02 | silent, reset ordered, 152 clashes, the only backup of up to 125 edits | 2,494 / 2,806 | 05:56, us | 28 | 13 GB | 2.9 GB |
| 17 | m08 | most work of all, 562 clashes, in a reset now | 17,752 / 2,387 | 07:42, us | 37 | 21 GB | 3.4 GB |
| own yes | hub | everything hangs on it; only after at least five workers have run for a day | | | | 39 GB | 3.6 GB |

**A person has to do something first:**
| Machine | What |
|---|---|
| m12 | decide whether it takes part again. Its sync stays off until the new program is in place |
| m13 | nobody answers there for 3.6 days, and nobody has looked at its work. It is one of the silent ones: when it is switched on, its sync should be switched off at once, before anything else |
| m04 (Linux) | refuses our key, silent for 4.9 days. Needs a program built for Linux; do not restart it (item 1 of `only-the-user.md`) |
| m05 (Windows) | sync off on purpose. Needs a program built for Windows, and a look at its unsent work first |
| m09 | no record at all: does it still exist? |
| m19 | retired, stays out |

## 2. Before each machine (about 20 minutes, mostly waiting)
1. **People:** whoever works there knows the hour, saves, and stops writing for its length. Somebody sits at the screen: macOS may ask for a permission, and only a click there answers it.
2. **Copies:** a new look at the recently changed folders, at most 30 minutes old. Files above 1 MB copied by the person at the machine (lists: `only-the-user.md` item 5, `unsent-files-over-1-mb.md`). Not covered either: files behind links, git's own folder, secrets, and "likely older versions" (7,000 to 16,000 a machine).
3. **Numbers before:** files, expected files, ground, turn length, memory, journal events, lost folder. Written down with the time.
4. **Room:** at least 10 GB free disk and 3 GB free memory (our choice). m03, m02, m20, m01 and m06 are close on disk.
5. **Reset orders lie on m02, m08, m12 and m22: "decide about the reset order, with you" is a step of its own.** While the order lies there and unsent work too, the new program sends nothing at all, new edits included, and shows `rebaseline-at-risk`; that is no fault. Confirming the order moves the never-sent files into the lost folder, probably not what anybody wants. The natural step is to take the order away while the program is stopped, before its first start; whether that is enough is still being proven. Until then nobody touches it. The healers wrote these orders on m02, m08 and m22, so without their pause a withdrawn order can come back: **for these three the pause is a condition.**
   Tested so far: change-sets' test "an ordered reset waits for the confirmation, also after a restart" is green since 08:35. **It must also be shown in the scratch trial before m22.** No order of a healer open; healers paused for this machine.
6. **Both old program files** on the machine in a second place, checksum noted; the new file's checksum equals the one you said yes to.
7. In its start program's folder there is no `native/build.json`: with it a machine builds the sync program from live by itself. One question to the machine, still to be asked everywhere.
8. A reset order (m02, m08, m12, m22) can be withdrawn only between "old program stopped" and "new program started", never later; the marker is moved to a second place, not deleted. The healers write a new order for a machine whose record is stale, which is exactly how a machine looks during the change: hence their pause.
9. No job of ours runs there; the machine is closed for jobs. No landing and no publication of tools meanwhile.

### The pause of the healers: two ways
| | A. Only the machine being changed | B. All twelve endangered machines |
|---|---|---|
| Which | one, from just before its change until its hour is over | m01, m02, m03, m06, m08, m11, m12, m15, m17, m18, m20, m22 |
| How long | 2 hours, then it ends by itself | up to 12 hours a time, then it ends by itself |
| Protects against | a restart or reset in the middle of the change | the same, and against what hit m22 at 02:29 on every one of them |
| What stays without help meanwhile | one machine that somebody is watching anyway | twelve: no restart of a dead sync, no freeing of disk space by other machines. m03 has 12 GB, m02 13 GB free |
| Does not stop | the machine's own watchdog, and a reset it orders for itself | the same |
| Command, run by the main session | `healer-pause.py apply 2 g1-m14 --write` | `healer-pause.py apply 12 g1-m01 … g1-m22 --write` |
| Tried | 8 of 8 cases in scratch; never written to the store | the same |

**A is enough for the rollout. B is for the days until then:** it is the only one that protects unsent work on machines whose turn is far off. Since the disk collections of other machines rarely free much there (28 December, 18:00, to 29 December, 05:33: 111 of 148 freed less than 1 GB), B costs little. My recommendation: B now, and A for each machine on its day if B has ended.

## 3. After the start: what we look at, and when we stop
**A silent machine starts in two steps** (proposal of change-sets, read in the program's text, to be shown in scratch first):
1. Switch the sync off, change the file, start. The new program writes down the old unsent work before its first turn, even with the sync off, and sends nothing.
2. Compare its list with our listing. Only when it is complete is the sync switched on. If it is not, nothing has left, and we stop without harm.

The list lies on the machine only (`.cache/f/boot/old-unsent.json`, and as `old-unsent` in its health record); the store does not get the number. So one short question to the machine is needed here. The command that shows and releases kept work is written but not finished. Also to be checked there: that the native program runs and not the older script version, whose behaviour with the switch nobody has read.

Old work that leaves is found by `old-work-left.py` (change-sets, `~/.local/share/semio/unsealed-2026-12-29/`): `freeze <machine> <file>` right before the change, then `check <machine> <file> <time>` every minute; exit 1 = STOP, exit 2 = cannot tell = do not start. Tried on a real case: m18 since 06:46, 889 old files found. It does not see: old text that was edited a little, files under a new name, deletions, and files in no list (above 1 MB, behind links). After a wanted release a new `freeze`.

Everything else is read from the store, without asking the machine, every 5 seconds by `m18-after-start.py` (it works for one machine today and gets the name as an argument before the trial). Two sessions see it: this one and change-sets. The person at the screen gets the word STOP by phone or in person, agreed before.

| What | Good | STOP |
|---|---|---|
| First record of the new start | within 5 min (m18, old program: 1 min 55 s) | none after 10 min |
| May send (`ground`) | `ok` within 15 min after the sync is on (m18: 3 min 44 s) | not `ok` after 30 min. Not on m02, m08, m12, m22 while the reset order lies there |
| Files | as before, moving with the fleet's number | 200 fewer than before while the fleet's number does not fall |
| Old work | none of it leaves without a release | **ONE** journal entry of the machine whose checksum stands in our saved list for that path (script of change-sets, from the store alone); or one put without a base over a file the fleet has |
| Length of a turn | about a minute (built for 60 s) | two over 5 min, or one over 15 min |
| Starts | 1 | a second one nobody ordered |
| Memory of the program | below the number before, measured at 10 and 60 min | over 5 GB, or less than 1.6 GB free on the machine (there our own guard steps in) |
| **All other machines** | their sync program stays the same: the field `daemonDigest` in the store | **any other machine that changes it** (`daemon-digest-watch.py`, runs since today) |
| Healers | nothing | any restart or reset order |

**One test of our own on each machine at the end:** a new small file in a ticket folder, handed over through the drop folder `.cache/f/hints` (a file `<name>.hint` with the path; the installed `repo` has no command for it yet), must arrive on the hub, and one written on the hub must arrive there.

Not visible in the store: whether each single file is still in its folder, and what went into the lost folder. For that one short question to the machine at the end of the hour, compared with the listing from before.
The limits are our choice, not measured, except where a measured time stands beside them. They are checked once more after the scratch trial.

## 4. The way back, and how long things take
**Healthy machine (sent before):** the same command with the old file, at the machine. Files sent meanwhile stay sent. About 5 minutes (4 s self-check measured on the hub's scratch folder; the rest is estimate).

**Silent machine:** (1) the person switches the sync off there; the installed program reads the switch in its first turn, before anything else, and an unreadable switch counts as off (read in its source, not tried). (2) We compare its files with the listing. (3) Only then is it decided: repair the new program, or the old file with the sync still off. The old program must not start with the sync on: it asks for its permission again, and about half of its starts since 25 December got it (change-sets' count). This way has never been tried on a real machine.

| Step | First two machines | Later ones |
|---|---|---|
| Before | 20 min | 15 min |
| Change and start | 5 min | 5 min |
| Watching | 60 min | 20 min closely, then the watch alone |
| Comparison at the end | 5 min | 5 min |
| Together | 90 min | 45 min |

m02 and m08 get the times of the first two, on a day of their own. After machine 2 nothing goes on until the next morning: some faults show only overnight.
All times are estimates until machine 1 is through.

## 5. When a machine takes jobs again
All of these for one hour in a row: ground `ok`; nothing waiting; turns below 60 s; one start; no file count that falls; tools equal to its own files. The kept old work may still lie there: it does not disturb jobs, but the people get the list.
The main session opens it, nobody else. m01 stays closed while its switch `SEMIO_READY=off` stands.

## Still open before anybody says yes
- The program: all tests green, two copies side by side in a scratch folder, its memory measured.
- Shown in scratch: a waiting reset is not carried out without a question; the old work is really kept at the first start; the way back of a silent machine.
- Shown in scratch: the list of old work is complete while the sync is off; a withdrawn reset order stays withdrawn.
- **m08:** what the new program does with a half-done reset is in no test yet. Not before a scratch scenario of its own.
- **m15:** its people were asked about the energy plugin (1,630 files; live does not compile there without them). An answer before its turn saves a round.
- **m14 is the choice for the first machine.** Compared 10:08 with m21 (10 real differences, 0.6 MB, and people working there: 3,505 own changes in 48 h) and m16 (93 differences, 5,213 changes, another program version). On m14 a tree frozen on 25 December lies below `.cache/live-tree` (201.5 MB, 24,160 files, 29 December 13:35); copy it first, from m14 itself, the gate shows nothing below `.cache`. Files above 1 MB and edits that kept the exact size are not covered.

## The machines that send normally: what lies only there (copied 29 December, 10:57)
Copied to the hub: files whose size differs from live's or that live does not have, up to 1 MB. **Not compared:** files of equal size but another date; there are too many of them (m16 about 73,000, m21 about 239,000), so a small number of real differences may still be among them.

| Machine | Copied | Mostly |
|---|---|---|
| m14 | 159 | test data of norm, written 19 December (149); 11 are not on live at all |
| m16 | 92 | `Cargo.lock` files and stdio, December 17 to 20 |
| m21 | 70 (new in this copy) | test data of norm, 19 December (68) |

Most look like older states, not fresh work; that is inferred from their dates, not judged file by file. For m14, the first machine: compare these 159 with the journals before its start, as the last check.

## Shows only once a new `repo` command is there (for the user's proposal)
- `repo fleet why-not-ready` says of m07, m10, m16 and m21 "stage native keeps failing, retrying in the background". That is wrong: the stage is held on purpose and nothing is tried again. Prepared: `degraded-held-stage` ("held on purpose, nothing is retried"); its Rust part is written, not compiled.
- `repo replica touch` (hand a file to the sync by hand) and the hub's own reinstall switch are in live's text only.

## Five machines wait for exactly this program (for the user's proposal)
**m02, m05, m08, m12 and m22** carry an order to reset themselves (m05 and m12 with the sync switched off). Under the program of 21 December, which runs there now, the end of such a reset goes by the date of the order alone: on m08 about 20,000 files of the last nine days would go out at once, on m22 newer work would leave its folders. A fresh order would make it worse: it would clear away everything unsent, also what was saved a minute before.
The new program judges each file by itself: own work that is younger than the fleet's version stays and is sent, only old states and files deleted since are set aside. So these five can take part again **only** with it, in this order: our packages live, then the program, then the sync. To be proven before: an edit made on an old version is held and shown, never sent over somebody else's part (trial by change-sets, nine cases, `join-again-m05-m12.md`).
m05 is a Windows machine: whether the new program can be built for it is asked.

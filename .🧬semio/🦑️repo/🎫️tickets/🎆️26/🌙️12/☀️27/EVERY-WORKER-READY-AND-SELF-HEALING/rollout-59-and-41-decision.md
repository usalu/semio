# Decision: start program 59 and mesh program 41

> **30 December, 06:35: no machine is copied completely in the strict sense.** Left out are files over 1 MB, ticket folders, folders unchanged for 14 days and edits of equal size older than 72 hours; the newest edits may have gaps too (`young-copy.py`), `slow-copy.py` makes them again. The full looks stand. No reset, restart or healer change rests on a copy named here alone.

> **29 December, 00:20: do not say yes to anything here yet, not even to step 1.** Ten machines (m01, m02, m03, m06, m11, m12, m13, m15, m17, m20) only receive and have not sent their own changes, some since 21 December. Step 1 restarts every daemon, and a restart can make them send days of old work over newer texts. First that work is saved. The same holds for every new native binary: its source asks for the missing permission again and again and would start the sending even without a restart.

28 December 2026, 23:15. Details: `rollout-59-and-41.md` in the ticket FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS.

**The question:** may we start with steps 1 and 2 below? Steps 3 and 4 need their own yes after the trial.

**Two programs that install themselves on every machine.** The *start program* (now 57) starts and watches the file sync. The *mesh program* (now 39) lets the machines reach, repair and clean each other.

## Today (measured, logs of 15 workers, 23:07 to 23:10)
- On 13 of 15 workers two helpers keep overwriting each other's copy of the mesh program, every 1.5 to 3.5 minutes. Only m03 and m16 are calm.
- So a repair of the mesh program under the same number does not hold there. Example: today's repair against deleting `~/semio-g1-m02-setup`.
- No failed call since 22:53 can be traced to it. By reading the code, a call can fail in the moment of a swap.

## What changes
- **59** ends the overwriting. Each machine also renews its sealed copy, the one m02 uses to clean itself.
- **41** no longer deletes unknown folders or provisioning folders, keeps set-aside work for 24 hours, and installs its service only for the account's own home.

## The steps
| Step | Sync stands still | Main risk | Way back |
|---|---|---|---|
| 1. The healer checks a new mesh program before installing it | the daemons restart once, about as in step 3 | small; it changes no mesh text | land the old files again |
| 2. One worker takes 59 and 41 for a day | that worker is out of the shared work for the day | it may need somebody at the machine | none to the old numbers: 59 and 41 stay installed there |
| 3. 59 for all | once per machine: 46 s, files in step after 1 min 42 s (measured once, on the hub) | if 59 ends later than 20 s after its start, nothing takes it back by itself | number 60 with the old content, prepared, never tried |
| 4. 41 for all, a day later | not at all (by reading) | a broken 41 cuts the machines off from each other, and nothing on them puts the old one back | number 42 with the old content, prepared, never tried |

The hub gets 3 and 4 like every machine, unless its sync is paused meanwhile, which also cuts off whoever works on it.

## Tested and not tested
- **41: not green yet (29 December, 01:30).** Own tests: 42 of 44 files green, the other two only needed new test data, repeat queued. Law on where the service is installed: green, 3 of 3. Main test on the hub: 55 of 59 cases green, 4 red, being analysed; one could be a real fault in the clean-up of old build folders. Emergency test: 17 of 18; the red one came from the test's sandbox and still has to be shown green in a second run. Build-outputs test: queued.
- **59 (from change-sets):** its program text is unchanged since 27 December, 17:33. On 28 December between 00:55 and 05:27 its 19 test files ran in the sandbox: 141 cases passed, 13 failed. 12 of the 13 fail with today's live program too (8 of them need system commands that the sandbox blocks). The last one, "a worktree below Documents is run by the launcher" (`🍎️launcher-first`), failed once with 59 and was repeated on 28 December, 23:24 to 23:32, on the loaded hub: three times with 59 and three times with live, all six green (9 of 9). It wants two starts within 3.5 seconds and uses only the wrapper `boot.sh`, which 59 does not change. So a slow moment of the machine is the likely cause, not 59.
  - Rust: 16 passed, 2 failed in the command line's conformance test. Live's text fails in the same two cases (run of 28 December, 07:50), so 59 does not cause them. Not run: a real start on a machine.
  - All files it builds on are still the same on live (checked 28 December, 23:12), but other files of the sync have moved since the runs. The tests should be repeated once before step 2.
- **Never tried on a real machine:** all four steps and both ways back.

## Before step 2
- Choose the worker. The plan names g1-m14. Its set-aside work has a copy on the hub; whether that copy is complete must be checked again first.
- None of this releases your hold on native programs.

**My recommendation:** not now. Once the old work of the ten machines is saved: yes to steps 1 and 2, after all tests of 41 and 59 are green and with somebody able to reach the trial worker. Not yet yes to 3 and 4. Waiting costs little, except on m02: there only the `.git` folder and the copy protect the backup, with or without this rollout.

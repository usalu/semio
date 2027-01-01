# The hand tool with the real programs (1 January 2027, 10:10 to 11:04)

`new-sync-by-hand.zsh` run by `hand-tool-trial.py` in the fence of `base-trial.sh`. Old program `fb1d489b`, new `5dcbf1db` (`second-build-program-15`). launchctl and ps were stand-ins; the store, the trees and the entry folder were scratch.

## A. The Mac does not go back to the published release by itself
Published, promoted release of the OLD program in the scratch store (form of the real `fb1d489b` record and marker, dated after the laying), the repo's real holds file, `machine.json` with origin `g1-m14`.

| Case | Found | Result |
|---|---|---|
| Held (real holds file) | 43 min after one restart, three release checks past the 30 min dwell: file, `repo.digest` and process unchanged | passed |
| Control: same running Mac, holds file releases `g1-m14` | old release taken within 2 min, digest `e13d499a`; `look` says "the new program was laid and is gone" | passed |

- A record as old as the real ones (dated before the laying) is not taken even without the hold: by reading, not run.
- So the protection for a newer release is the `native` hold alone. Whoever releases `g1-m14` there gives it the published program.

## B. `back` killed between its steps (SIGKILL on the script)
| Killed | State after | `look`, then `back` again |
|---|---|---|
| after the switch is off | sync off, new program runs | good end: old program, sync off, nothing of five left |
| after the service stopped | sync off, new file, nothing runs | good end |
| after the old file is placed | sync off, old file, nothing runs | good end |
| before the start | sync off, old file, nothing runs | good end |
| switch file cannot be written | `back` ends, same process, same file, same digest, no switch | passed |

Never old program with the sync on. `look` alone repairs nothing; it says what is not right.

## The steps
| Step | Found | Result |
|---|---|---|
| 0 | old program, only receiving (its seal taken out of the store), holds 3 changed and 2 new files | passed |
| 1 `check` | all ok | passed |
| 2 `lay` | old file kept, new one runs; while it only receives a file of `a` arrives, the joining file is joined, none of the five leaves | passed |
| 3 `look` at 2 min | 5 held, "all as it should be so far; not sending yet" | red: my trial looked for the words in another order |
| 4 | published under the program's sum after 619 s, seal found after 679 s, sends; a new file reaches `a`; none of the five | passed |
| 5 `back` | sync off, old program, none of the five in 3 min | passed |
| 5b | the script daemon starts instead of the program: `lay` goes back by itself, sync off | passed |
| 6 | old program sealed, sync on again: **sends 5 of 5** within 5 min, all arrive on `a` | noted |
| 7 `lay` again | list keeps the five and adds the two new unsent; none leaves; new work arrives; a sealed copy was already there, so it sent at once | passed |

Times (tiny tree): `check` 5 s, `lay` 47 to 60 s, `look` 1 to 6 s, `back` 34 to 45 s. Summing the code of the hub's live tree as `check` does: 14 to 23 s.

## What did not fit the real program, and was mended in the script
1. **`check` would have said STOP on g1-m14.** The two known programs were read as one entry (a quoted default was not split). The first scratch run with a fake program had overridden that line.
2. **The name the program waits for.** `attest.json` often names none: a program that is admitted but has no build just waits, and `attest.code` is the old one. `check` now sums the code of the Mac as the program does (checked against a second implementation, and it gave the hub's published `pending.code`).
3. `mktemp` now uses `TMPDIR` (matters in the fence only).
4. Added on order: a sound sealed copy under the program's sum is reported and `look` then expects "sends" after 2 minutes; `look` names the daemon; `lay` goes back on the script daemon.

## Not run
- The own short run "sealed copy laid beforehand" (`--part=sealed`): waits for the word, after the memory trial. Step 7 met the case by chance; its 2-minute rule was not tested.
- Anything with `launchd`, the real boot program, a real tree, or a real Mac.

A first run was stopped at once: my stand-in was named `launchctl` and the script's scratch guard refused it, as it should.

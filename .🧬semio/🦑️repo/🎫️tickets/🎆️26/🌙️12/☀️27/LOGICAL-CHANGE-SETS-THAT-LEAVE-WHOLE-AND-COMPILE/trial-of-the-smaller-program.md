# 🧪️ The two trials of the smaller sync program (prepared 31 December; neither has run)

## Do the old scripts fit
| Script | Fits |
|---|---|
| `base-trial.sh` (sandbox, `TRIAL=`) | yes, used unchanged |
| `base-trial.py` | no: expectations of the larger program, one program only, no key, no seal found later |
| `next-binary-trial.sh` | no: builds on the hub from a stage, writes into another session's folder |
| `memory-trial.py` | no: one program a run, a new journal copy each time, never sends, disk checked only at the start |

New: `trial-common.py`, `program-trial.py`, `memory-pair-trial.py`. Old program: `fb1d489bee6b1ff43b9af8d6533f8103549c396a83b92c89f23950efc9ef9ce7`, `/Users/Shared/semio-store/v1/native/darwin-aarch64/001797831175781-fb1d489bee6b1ff4/repo` (same bytes under `v1/bootstrap/code/e13d499a…`).

## Commands (from the repository root, one after the other; `repo` = the built file)
```zsh
T="$PWD/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/LOGICAL-CHANGE-SETS-THAT-LEAVE-WHOLE-AND-COMPILE"; OLD=/Users/Shared/semio-store/v1/native/darwin-aarch64/001797831175781-fb1d489bee6b1ff4/repo
repo capacity run --memory=2048 -- env TRIAL=program-trial.py zsh "$T/base-trial.sh" ~/.local/share/semio/change-sets-release-out/repo ~/.local/share/semio/trial-program-1 --old=$OLD
repo capacity run --memory=4096 -- env TRIAL=memory-pair-trial.py zsh "$T/base-trial.sh" ~/.local/share/semio/change-sets-release-out/repo ~/.local/share/semio/trial-memory-1 --old=$OLD
```

## Rows
| Row | What | Passed |
|---|---|---|
| 1 | new file, git takes 40 s | new program: the other side has it within 240 s; old program beside it, same git: not sent |
| 2 | edit, both directions | each side has the other's text within 180 s |
| 3 | unsent new and changed file at the change old to new | 180 s: neither sent, other side unchanged, status `old-unsent` `2 + 0` |
| 4 | the list | two equal copies, takes 1, exactly those two rows, same bytes after a restart |
| 5a | old program back | noted, not judged: what it sends |
| 5 | forward again | takes 2, what the old one left unsent is on the list and stays; the old program did run |
| 6 | private key | new: no put, no blob, a file beside it sent; old program sends its own key (control) |
| 7 | seal found later | nothing while unsealed; after the seal new work leaves, old does not |
| 8 | two installed old programs, new one sealed, our source in neither folder | 20 min or more: both old files, digests and processes unchanged |
| 9 | control: our source in one folder | within 40 min that one installs the new program, the other does not. If it does not, row 8 proves nothing |

## Duration and memory (estimates, nothing measured)
Program trial 45 to 90 minutes at load 70; up to eight small daemons, under 2 GB, under 1 GiB of disk. Memory trial 50 to 80 minutes; one daemon at a time, 1.5 to 3 GB; journals 1.1 GiB copied once and cloned, under 5 GiB of disk; 69 GiB free at 18:23; refuses below 28, stops below 25.

## What they cannot show
- Old deletions: the build has no guard for them (`next-binary-old-deletions-stage` is not in it).
- Memory of a Mac: the scratch register has 2000 files, not 1.5 million, and no blobs lie in the scratch store, so fleet paths only queue. Whether either program sends, and so builds its history table, in that state is not known: see `new files sent`.
- A real store over the network, the share's caching, load of a real worker, macOS consent dialogs, the service shim and the healers.
- Another operating system; a Mac running 48ceffa6; a reset order lying on a Mac; arriving texts over unsent ones; the 30-minute self-approval of a published record (nothing is published).
- Whether the new program goes back to a sealed copy under live's digest (point 3 of `one-machine-only.md`).

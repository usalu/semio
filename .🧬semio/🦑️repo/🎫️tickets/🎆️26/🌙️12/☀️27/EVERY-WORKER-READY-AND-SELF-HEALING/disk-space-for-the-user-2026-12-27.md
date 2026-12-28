# 💽️ Five workers are short of disk space: what lies there, and what you can decide

27 December 2026, 13:20. Read-only: nothing was deleted, moved or opened. Sizes in GiB, from each machine's own disk count.

**In short:** all five machines have less than the 24 GiB the fleet wants free. The automatic clean-up runs, but on m15 it cannot reach its goal: it throws away useful build results about every hour. Most of the space lies in folders only you can judge.

| Machine | Disk | Free now | Missing to 24 | Count complete? |
|---|---|---|---|---|
| g1-m06 | 228 | 9.1 | 15 | nearly (12 not found) |
| g1-m12 | 228 | 10.5 | 14 | yes |
| g1-m01 | 228 | 11.6 | 12 | yes |
| g1-m15 | 228 | 21.3 | 3 | **no, 97 not found yet** |
| g1-m11 | 228 | 23.5 | 0.5 | yes |

## Your decisions, biggest gain first

| # | Machine | What | Up to | The question for you |
|---|---|---|---|---|
| 1 | m12 | `~/Library/Caches` | 92 | Which programs' caches may go? **Not the folder as a whole**: the repo keeps live data in `semio/state` inside it |
| 2 | m11 | `~/.l` | about 80 | Nothing by hand yet. The clean-up recognises only 6 of the 88 GiB (in use); the rest is unknown to it. May we look at the folder names there and bring you a list? |
| 3 | m01 | a second volume, `/Volumes/SemioBuild` | about 35 | Still needed? The size is inferred, not measured |
| 4 | m01 | `~/.rb`, a second copy of the repo | 34 | Still needed? It is in use now and may hold work that exists nowhere else, so look before deleting |
| 5 | m06 | `~/t` | 31 | What is it? We do not know |
| 6 | m11 | `~/.lp` and `~/o` | 15 | What are they? We do not know |
| 7 | m11, m12, m15, m06 | git history in the repo folder, `.git` | about 9 each, estimated from the hub | An old full copy of the history lies beside the present one. It may go once you decide whether `.git` stays shared between the machines (separate note) |

**Please keep your hands off these for now**
- m06: files that exist only there are not all saved yet (five of them are above 1 MiB). m02 has the same problem.
- m12: its syncing was switched off on purpose by somebody last night. Do not switch it on before there is space.
- On every machine `Documents/semio/.cache/f/lost`: small, but it can be the only copy of somebody's work.

## The ten largest things per machine

"Repo" = belongs to our repository and its build tools. "Can go" says what is safe by the rules of our own code. Folders overlap and copies share space, so the rows add up to more than the disk holds.

### g1-m01
| Size | What | Belongs to | Can it go? | Who decides |
|---|---|---|---|---|
| 59.8 | `~/Documents`, mostly the repo | repo | only its caches, by the clean-up | fleet |
| 33.7 | `~/.rb`, second copy of the repo | you or an AI session | perhaps | **you** |
| 17.2 | `~/.l`, build copies | mostly repo, we think | not known: the clean-up recognises under 1 of it | fleet looks, then you |
| 15.8 | `/Applications` | programs | what you no longer use | **you** |
| 12.4 | `~/.cache`, tool caches | mixed | partly | fleet, then you |
| 8.2 | `~/Library/Application Support` | programs | no | you |
| 6.2 | system downloads (simulators, models) | macOS | through the system settings | you |
| 4.9 | `~/Library/Caches` | programs | partly | you |
| 3.7 | `/Library` | macOS and programs | no | |
| 2.8 | system databases | macOS | no | |

### g1-m06
| Size | What | Belongs to | Can it go? | Who decides |
|---|---|---|---|---|
| 91.5 | `~/Documents`, mostly the repo | repo | only its caches, by the clean-up | fleet; see above |
| 30.6 | `~/t` | unknown | unknown | **you** |
| 18.6 | `~/.l`, build copies | repo | old ones, by the clean-up | fleet |
| 18.2 | `~/.cache`, tool caches | mixed | partly | fleet, then you |
| 10.0 | `/Applications` | programs | what you no longer use | you |
| 7.5 | `~/Library/Caches` | programs, a part repo | partly | you |
| 6.1 | `~/Library/Application Support` | programs | no | you |
| 5.6 | system downloads | macOS | through the system settings | you |
| 5.4 | temporary folder of the user | programs | mostly gone after a restart | you |
| 2.9 | system databases | macOS | no | |

### g1-m12
| Size | What | Belongs to | Can it go? | Who decides |
|---|---|---|---|---|
| 92.4 | `~/Library/Caches` | programs **and** repo | parts of it, never the whole | **you** |
| 49.5 | `~/Documents`, mostly the repo | repo | only its caches, by the clean-up | fleet |
| 39.7 | `~/.cache`, tool caches | mixed | partly; not broken down | fleet, then you |
| 26.6 | `~/.l`, build copies | repo | old ones, by the clean-up | fleet |
| 13.8 | `~/.local`, data of command line tools | mostly repo | not known | fleet |
| 10.0 | `/Applications` | programs | what you no longer use | you |
| 6.1 | `~/Library/Application Support` | programs | no | you |
| 5.7 | system downloads | macOS | through the system settings | you |
| 5.0 | temporary folder of the user | programs | mostly gone after a restart | you |
| 2.4 | system databases | macOS | no | |

### g1-m15 (count incomplete: 97 GiB not found yet, most likely in the first rows)
| Size | What | Belongs to | Can it go? | Who decides |
|---|---|---|---|---|
| 9.5 so far, at least 45 by another count | `~/Documents`, mostly the repo; `.git` alone 17.3, tickets and tools 9.2 | repo | only its caches, by the clean-up | fleet |
| 13.9 | `~/.cache`, tool caches | mixed | partly | fleet, then you |
| 11.4 so far | `~/.l`, build copies; one image of 9.2 is in use | repo | old ones, by the clean-up | fleet |
| 9.6 | `/Applications` | programs | what you no longer use | you |
| 6.0 | `~/Library/Application Support` | programs | no | you |
| 5.7 | system downloads | macOS | through the system settings | you |
| 4.2 | temporary folder of the user | programs | mostly gone after a restart | you |
| 3.8 so far | `~/.frz` and `~/.frz-native`; the second holds a copy of the repo | you or an AI session | unknown | **you** |
| 3.1 | `~/Library/Caches` | programs | partly | you |
| 3.1 | Rust compilers | repo and you | old versions | fleet |

### g1-m11
| Size | What | Belongs to | Can it go? | Who decides |
|---|---|---|---|---|
| 87.7 | `~/.l`, build copies | mostly repo, we think | not known: the clean-up recognises only 6 of it | fleet looks, then **you** |
| 81.0 | `~/Documents`, mostly the repo; `.git` alone 17.5 | repo | only its caches, by the clean-up | fleet |
| 10.0 | `/Applications` | programs | what you no longer use | you |
| 9.8 | `~/.lp` | unknown | unknown | **you** |
| 7.4 | temporary folder of the user | programs | mostly gone after a restart | you |
| 6.5 | `~/Library/Application Support` | programs | no | you |
| 5.7 | system downloads | macOS | through the system settings | you |
| 4.9 | `~/o` | unknown | unknown | **you** |
| 4.3 | `~/.cache`, tool caches | mixed | partly | fleet, then you |
| 3.7 | `~/Library/Caches` | programs | partly | you |

## Before the repo's own clean-up runs

This shows for one machine what it would remove, without removing anything:

```bash
repo fleet collect g1-m11 --dry-run
```

It writes a request into the fleet store, so none of us has run it yet.

## Not known
- What fills the 97 GiB of m15 that are not counted yet. The count goes on by itself.
- How much a deletion on m15 really frees. A complete count at 10:18 found 318 GiB of files while only 207 GiB of the disk were used. So many files there share their space, and deleting one copy may free little.
- What most of `~/.l` on m11 and m01 is. Copies that share space are counted more than once, so deleting may free less than the size shown. That holds for all rows.
- What lies in `~/t`, `~/.lp`, `~/o` and `~/.frz`. Only names and sizes were read, no contents.

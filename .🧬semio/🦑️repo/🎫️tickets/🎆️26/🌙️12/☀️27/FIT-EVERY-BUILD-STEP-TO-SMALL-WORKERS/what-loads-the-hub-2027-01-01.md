# What the hub's load is made of (1 January 2027, 06:31 to 06:42)
Measured by difference with `hub-load-by-delta.py` (120 s) and `short-lived.py` (45 s), no special rights. Load 45 to 52, 10 cores, 0 to 8 % idle, 55 to 58 % of the time in the system.

## Shares
| Share | Cores | How known |
|---|---|---|
| Programs that begin and end in between: 63 to 86 new ones a second, most live less than 0.1 s | **about 3.9 of 10** | computed: 9.2 busy minus 5.4 for programs seen by `top` |
| The hub's own pool children for the graph (4 to 5) | **1.3 to 1.9**, and 61 % of all system calls (129,000 of 212,000 a second) | `top` |
| Kernel | 0.8 | `top` |
| `nfsd`: 8,500 requests for file facts, 1,500 reads, 1,000 look-ups a second from the Macs | 0.7 | `top`, `nfsstat` |
| Our standing roles (`🛰️sidecar`) | 0.5 to 0.6 | `top` |
| One `git grep` of worker-readiness, running since 05:05 | 0.4 to 0.8 | `top`, `ps` |
| Desktop: WindowServer, Claude, Spotlight, `fseventsd` | about 0.9 together | `top` |

## Who starts the short programs
| Starter | A second | What |
|---|---|---|
| Worker status display (`👷️worker-status serve`) | 7 to 18, in bursts of 20 to 40 | `ps -o etime= -p <pid>`, one per agent row: **106 per look** |
| The hub's pool role | 5 to 18 | mostly `vm_stat` and three `sysctl` per look at the machine (by reading and one trial); not followed to the end |
| The sessions' waiting loops and commands | about 10 | five sessions; `sleep`, `pgrep`, `ps`, `grep`, `find` |
| `exposed-before-a-landing.py`, `own-files-walk.py`, `locks-secure.py` | 3 to 4 | `repo … mesh` calls, each several programs |
| fast-landings' chain (papers, rounds, guards) | 2 to 3 | |
| `prove-then-lend.sh`, `stay-lent.sh`, `watch-pieces.sh` | 1 to 1.5 | |

## Cures
1. **`the-worker-status-asks-the-kernel-once-stage`** (4 files): asks the kernel instead of `ps`. Tried with live's data at 06:41: a look costs 0 `ps` and 0.07 to 0.1 s instead of 106 `ps` and 0.8 s. It runs on every Mac, not only on the hub.
2. **`a-crowded-machine-drops-its-pool-children-stage`** (4 files): above a load of 2 per core (20 here) the pool keeps no child. Until now it only takes no FURTHER one. Saves 1.3 to 1.9 cores on the hub for 1 to 2 projects a minute.
3. To write: one look at the machine without four programs (`📡️sampling`), for all roles.
4. Loops and searches of the sessions: asked to rest or look less often.

## Not known
- How much of the 3.9 cores each starter costs; I only have numbers of starts. At an equal cost per start the worker status would be 0.4 to 0.9 cores.
- The load after the cures. The aim of below 20 is not proven by this.

## 06:52 to 06:58: the pool's register of children, the largest single starter
**Corrected:** the pool's short programs are not `vm_stat` and `sysctl`. A look at the machine costs one or two `ps` in ten seconds (tried with its own function).
- `.cache/f/owner-pool-children` held **3,024 records** of children, middle age 24 days. A child that is killed never removes its own, and nobody else did.
- About every 2 s the pool read all of them twice and started `ps` for each number that some program has today (25), up to twice. Every Mac whose register grew the same way does this.
- **Done on the hub at 06:54:** `stale-pool-children-aside.py --move` moved 3,007 records aside to `.cache/f/owner-pool-children-stale-20270101065434` (process gone: 2,984; number given to a program with another start time: 23). Nothing deleted. Way back: move them back.

| | before | after |
|---|---|---|
| programs started by the pool, a second | 17.4 | 0.2 |
| the pool's own processor time | 18 % of a core | 6 % |
| whole machine, a second | 71 | 58 |

- **For all Macs:** `the-pool-forgets-children-that-are-gone-stage`, (sum of 07:00 in the message to fast-landings; f0cc017a… is void), 3 files. Its program lies among the shared command inputs of the Rust projects, so it belongs BEFORE the whole graph read.

## 07:49: after the landings so far
```
07:48:58 given out 848 = 21/s, seen 541, gone before a look 179
ended in the time, by program: number, mean life ms
by the top of the chain
    53   1.3/s  bun  <=  bun 🌐️remote-execution/🛰️sidecar/🟦️.ts < Application < bun fleet/entry/boot.mjs < sh fleet/entry/boot.sh
    37   0.9/s  scenarios-d0bdb  <=  scenarios-d0bdb9fb827dde02 < Python ☀️27/LOGICAL-CHANGE-SETS-THAT-LEAVE-WHOLE-AND-COMPILE/test-program-trial.py < bun role:door-k
    28   0.7/s  bun  <=  bun 🌐️owner-pool/🧒️child/🟨️.mjs < bun 🌐️remote-execution/🛰️sidecar/🟦️.ts < Application < bun fleet/entry/boot.mjs
    23   0.6/s  bun  <=  bun 🛡️warden/⌨️main/🟦️.ts
    22   0.6/s  sh semio/rce-watch/prove-then-lend.sh  <=  sh semio/rce-watch/prove-then-lend.sh < sh semio/rce-watch/stay-lent.sh
    15   0.4/s  zsh .claude/shell-snapshots/snapshot-zsh  <=  zsh SESSION mmsgtpaqewsx < Application
    15   0.4/s  zsh .claude/shell-snapshots/snapshot-zsh  <=  zsh SESSION qlckcvptfofr < Application
    13   0.3/s  zsh .claude/shell-snapshots/snapshot-zsh  <=  zsh SESSION owvhpcymfubh < Application
    11   0.3/s  git rev-parse  <=  scenarios-d0bdb9fb827dde02 < Python ☀️27/LOGICAL-CHANGE-SETS-THAT-LEAVE-WHOLE-AND-COMPILE/test-program-trial.py < bun role:door-ker
```

# 🧾️ Which program runs on which worker (30 December 2026, 20:15)

Read from the workers' own answers and their published install logs. Nothing was run on a worker.

**A worker has two native programs, and they are of different days:**
1. **The sync program** in the start folder. It comes from the fleet.
2. **The `repo` command**, which jobs and the booking gate use. Every worker has a copy with an id of its own; where a log is left, it was built on that worker.

Fleet builds in the store: `fb1d489b…` (21 December, 06:32, generation 41db3ec7) and `be2ef157…` (22 December, 08:13, generation f13dd8e5). lean-builds measured these two (`native-trial-result-2026-12-30.md`): the first uses its built-in policy (floor 20 %, lane 2,048), the second takes the policy of the checkout.

## 1. Sync program
| Machines | Program |
|---|---|
| m01, m02, m03, m06, m07, m08, m10, m11, m14, m15, m17, m18, m20, m21, m22 | the one of **21 December** (`fb1d489b`), all 15 |
| m12 | another one (`1a3ad2ef`), date not known |
| m16 | another one (`bffcd01e`), date not known |
| m04, m05, m09, m13, m19 | not asked in this round |

## 2. `repo` command
| Machine | Installed | How sure |
|---|---|---|
| m21 | 22 December, 08:44 | log names the present id |
| m02 | 22 December, 11:17 | the same |
| m18 | 22 December, 11:21 | the same |
| m11 | 22 December, 13:07 | the same |
| m15 | 22 December, 13:10 | the same |
| m06 | 27 December, 04:10 | the same (the time is that of the log file) |
| m13, m20, m07 | not the one in their log (22 December, 08:41, 10:51, 14:32), so probably a later one | inferred |
| m01, m03, m04, m08, m10, m12, m14, m16, m17, m22 | not known: no log of the present id left | open |
| m05 | reports no id | open |

None of the nine logged copies is byte for byte one of the two fleet builds. So **no worker is proven to run the measured program of 22 December as its `repo` command.**

## What follows
- Six workers have a `repo` command built after 08:13 on 22 December. That they take the checkout's policy like the hub's program is **inferred** from the date: which source each of them was built from is not recorded.
- For ten workers and m05 the date is open; one of 21 December among them would judge with the old floor and lane.
- The sync program of 21 December is on all 15. It matters for the lane only if the sync itself books through the gate; not checked here.
- **The proof that settles it:** what floor the worker's own `repo capacity status` names. On 16 GB, 3,276 MB means built-in policy, 2,457 MB means the checkout's. No published record names it, and it is not among the fleet's operations I know of; to be asked once per worker by a small read-only operation, or together with the next one that is built.
- For the native release: one release replaces both programs and ends the difference.

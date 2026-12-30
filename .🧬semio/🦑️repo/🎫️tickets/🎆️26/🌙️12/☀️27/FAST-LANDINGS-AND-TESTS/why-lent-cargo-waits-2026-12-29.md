# Why a lent cargo gate compiled nothing in 15 minutes (29 December, g1-m16)

Reading only. **Measured** = a figure somebody observed or a file I read on the hub. **Read** = the code says so. **Inferred** = my conclusion. The code is live's text of 29 December; what g1-m16 ran (its sealed tool state and native binary) was not checked.

Paths: `B` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build`, `H` = `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity`, `N` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🏃️script-runtime`.

## Result

- 272 MB was never booked. It is what the ledger **charges** a settled grant: 16 MB held + `retainedKeepMegabytes` 256, from `settledAfterMilliseconds` 900,000 on (the grant was 917 s old).
- The booking was very probably **702 MB**, not the 1536 `worker-only.ts` asked: the hub's learned peak `cargo` = 610 MB replaces the declared need, 610 x 1.15 = 702.
- 16 MB for the whole process tree rules out every wait inside a `bun` runtime, among them the candidate "the inner `repo cargo` waits at the capacity gate". What is left are waits in the native `repo` binary, before `bun` starts. The best fit is **parking**, but it needs a condition nobody measured (8 or more live waiters on m16). Not proven.

## The two numbers

Measured: grant `fleet:cargo` 272 MB, 16 MB in use, 917 s old, at 02:25:28. `.cache/f/offload-test/.cache/f/gate-peaks-tree/c/cargo.peak` on the hub holds `{"1":610}`, last written 26 December 10:01. `🗑️generated/wo-cargo.log` holds the start line at 02:10:04 and no line from the worker.

Read:
- `B/🌐️remote-execution/🚀️offload/🔬️checkout-test/🔌️client/🟦️.ts:98` `need=checkoutTestNeedV1(input.needMegabytes, learned)`; `…/📐️policy/🟦️.ts:223-226`: a learned peak wins over the declared need: `min(16384, max(512, ceil(learned x 1.15)))`.
- `…/🔌️client/🟦️.ts:149` writes the peak of every answered run, however little it built.
- `B/🌐️remote-execution/🛰️agent/🎟️lease/🟦️.ts:19-21`: the worker books that declared figure; `jobs: 1`, `retainReservation`.
- `H/📏️decision/🟦️.ts:453-458` charge = `min(reserved, max(ceil(held x 1.25), held + 256))` after 900 s; `:515-521` the charge is the smallest of the settled, elastic, idle and unobserved figures.
- `B/🌐️remote-execution/👷️worker/🟦️.ts:827`: "in use" is the tree of the task's process, 0 before one is attached; `H/📡️sampling/🟦️.ts:537` walks it by parent links (footprint, so swapped and compressed pages count).

Inferred: `max(ceil(16 x 1.25), 16 + 256)` = 272, exactly the measurement. A process was started (16 is not 0), and no `bun` lived under it.

## 1. Every wait between the start of the command and rustc, in order

The command is `repo cargo … check … --jobs N -p …` in the overlay (`…/👷️worker/🟦️.ts:70-74`, `B/🦀️rust-change/🟦️.ts:261`).

| # | Place | Waits for | Own bound | Prints | 16 MB for 917 s? |
|---|---|---|---|---|---|
| 0 | before the start, inside the agent: serve verdict and promotion, replica cut, needs, overlay build (`…/👷️worker/🟦️.ts` `decide`) | landing state, replica | action timeout | per step | **No**: no task process yet, "in use" would be 0 |
| 1 | native front (`repo-dispatch`), self-reinstall | install lock | not read | not read | Unlikely: jobs run with `SEMIO_REPO_SELF_REINSTALL=off` (`B/🏛️sealed/🔣️.json:64`) |
| 2 | **parking**: `N/🦀️.rs:750` → `N/🅿️parking/🚪️door/🦀️.rs:27`, loop `N/🅿️parking/🦀️.rs:84-112` | fewer than 8 live waiters in the machine's ledger queue (`maximumSpawnedWaiters` 8, `:77-82`); only without an inherited grant, `cargo` included (`:116`) | **none** (ends with cancel, or when its parent goes) | one line on stderr: "Waiting for host capacity before starting (no runtime is running for this request yet)" | **Yes** |
| 3 | runtime provisioning: `N/🦀️.rs:425` → `N/📥️adoption/🦀️.rs:104-150` | a peer's download lock, or a download | 1800 s (`:115`); a lock older than 1200 s is removed | "waitingForPeer" | Yes, but only if the pinned runtime is missing on m16; a worker that serves jobs normally has it |
| 4 | first `bun`: snapshot door `B/📸️snapshot/🚪️door/🟦️.ts:105` (remote store), `:121` (healthy tree), `:85-91` and `:117` (preparation grant), capture lane lease | store, edit health, capacity, lease | several, not read one by one | yes | **No**: a waiting runtime is 50 to 300 MB (`N/🅿️parking/🦀️.rs:1`) |
| 5 | cargo operation gate: `H/🎫️gate/🟦️.ts:517` loop, `:525` warden hold, `:577` borrow from an ancestor's grant | 1536 MB fixed, `batch`, no minimum declared (`B/🔣️policy.json`, operation `cargo`) | batch 300 s only for what can never fit, 30 min starvation, a warden hold none | waiting lines every 5 s | **No**: `bun` |
| 6 | cargo's own locks (target directory, package cache), registry | peer, network | cargo's | "Blocking waiting for file lock" | **No**: cargo and its `bun` parent |

Not read, so neither counted nor excluded: graph seal, dependency stage and `node_modules`, the fleet unit cache, other native steps of `prepare` (`N/🦀️.rs:103-500`).

## 2. What the measurement excludes and leaves

Excluded (inferred): 0, 4, 5, 6. That includes "the inner gate asks the ledger again as `batch`" as the thing that was waiting.
Left: 2, 3, 1, an unread native step, and one blind spot: a `bun` whose parent had died is not counted (`B/🌐️remote-execution/👷️worker/📏️task-memory/🟦️.ts`).

## 3. Could the inner request ever have been admitted? (m16)

Only matters if the inner command had reached its gate. Figures of 02:27:50 from `why-workers-refuse-2026-12-29.md` (measured there; 02:25 has no full sample): available 5524 MB, floor 2457, not yet resident 210, so at most **2857 MB** could be given. Booked then: actions 1074 and 1045, graph service 361, unadmitted 164.

- The request needs 1536. 2857 - 1536 leaves 1321; with 1024 MB kept for the light lane 1833 remain. **Arithmetically yes** (inferred). What the grants already hold is inside "available", so they are not subtracted again.
- Borrowing the outer grant: **no**. 702 MB booked is less than 1536, and a lender must cover the least need.
- A warden hold refuses everything, and the same page reports the warden at guard at 02:25 to 02:26. During a hold: no, without a deadline.

## 4. Does `inner-cargo-under-its-grant-stage` cure what is left?

Read: it hands the job's reservation on to the inner command and caps `--jobs` at `max(1, floor(booked / 1536))`.

- **Parking: yes.** With the grant in the environment the command never parks (`N/🅿️parking/🦀️.rs:118-122`).
- A download wait or an unread native step: **no**.
- What is handed on is the booked row (702), not the charged 272. With it the inner cargo starts at once, inherited, with one job (the lease books `jobs: 1`): it runs, one unit at a time. It neither waits for admission nor fails there. A unit above 702 MB (a rustc unit may take 1536, 3647 was seen) is stopped only while the machine is under its floor; a growth request can wait at the gate (inferred).
- To work at once and at speed the outer job must book at least **1536 MB per job** (k jobs: k x 1536, cap 6144) and record k as the grant's jobs. Two things stand in the way: the learned `cargo` peak overrides the declared need downwards (610 → 702), and the lease always books one job. A run that built no crate should teach no peak, and the stored 610 should go.

## 5. The smallest measurement that decides (one worker, no debugger)

While one lent cargo gate waits on an idle worker, run there once, reading only:

```
python3 -I -c 'import os,glob,subprocess;d=os.path.expanduser("~/Library/Caches/semio/host-capacity");print("queue",len(glob.glob(d+"/queue/*.json")),"parked",len(glob.glob(d+"/parked/*.json")));print(subprocess.run(["ps","-axo","pid,ppid,etime,rss,command"],capture_output=True,text=True).stdout)' | grep -E 'queue |PID|repo|bun|cargo|rustc'
```

and take the job's stderr. It decides:
- `parked` at 1 or more and the parking line on stderr: parking. `queue` says who fills it.
- the deepest process of the job is native `repo`, `parked` 0: a native step; the stderr line names a download wait, otherwise set `SEMIO_REPO_PROFILE=json` on the next run and read the last phase.
- a `bun` under it (then "in use" is well above 16 MB): its command line and last `[capacity]` line name the gate.
- a `bun` with parent 1: the blind spot.

## Stage `lent-cargo-books-what-it-needs-stage` (written, nothing run)

Generator `lent-cargo-books-stage.py`; `after: []`, on live's text of 29 December. It replaces `inner-cargo-under-its-grant-stage`, which stays where it is and must not be landed. `B` = `…/🏗️build/🌐️remote-execution`, `C` = `B/🚀️offload/🔬️checkout-test`.

| File | Change |
|---|---|
| `C/👷️worker/🟦️.ts` | the cargo gate is `reserved`, with `jobsPaid`; `checkoutRunArgumentsV1` caps `--jobs` |
| `B/👷️worker/🟦️.ts` | starts the command with the capped arguments |
| `C/📐️policy/🟦️.ts` | a cargo need is never below `gate.memory.ceilingMegabytes` (1536), so the stored 610 asks 1536; `checkoutTestTeachesPeakV1` |
| `C/🔌️client/🟦️.ts` | passes the class; learns a peak only when it teaches |
| `C/🧪️tests/🟦️.ts`, `C/🧪️tests/🎟️lent-cargo/{🔣️.json,🐍️.py,🟦️.ts}` | vectors, Python oracle, four tests |

The place for the floor is the policy (pure, one owner of "what a gate asks"); the client only says which class it is. A peak that did teach still cannot raise or lower the need below one unit.

**Jobs (point 3): left out.** `tryHoldHostCapacityV1` (`H/🎫️gate/🟦️.ts:692`) refuses any lent hold other than `minimumJobs = preferredJobs = 1` with `perJobMegabytes = 0`, so k jobs need a change of the capacity gate, its law and every language that ports it. Description: let a lent request say `minimumJobs = preferredJobs = k` with `fixedMegabytes = k x 1536` and `perJobMegabytes = 0`, keep all-or-nothing, have the lease set `k = max(1, floor(megabytes / 1536))` for the class `cargo` (the cores of the grant are then k x `cpuPerJob`), and have the requester ask `jobs x 1536`. Until then a lent cargo gate compiles one unit at a time.

**Deploy (read, not tried):** `C/📐️policy/🟦️.ts` is in the source closure of the hub's cache and scheduler services (their `runtime-closure.json`), so both restart, and the closure gains `🦀️rust-change/🔣️.json`. Workers renew the tools; the two worker files are the agent's code.

**Shared files with open stages:** `publishing-holds-a-broken-file-stage` (`C/👷️worker`, `C/🧪️tests`, on live), `inner-test-under-its-grant-stage` (both worker files), `job-is-denied-the-real-store-stage` (`C/👷️worker`), `type-check-books-its-peak-stage` (`C/📐️policy` and `C/🔌️client`; it changes the signature of `checkoutTestPeakKeyV1` on the lines beside these), `inner-cargo-under-its-grant-stage`. Older `check-*` and `*-on-workers` stages hold these files on older bases. Whoever lands second rebases.

**Parking:** it deserves a small stage of its own: a repeated line naming how many wait and who, and a bound after which it says why it gives up.

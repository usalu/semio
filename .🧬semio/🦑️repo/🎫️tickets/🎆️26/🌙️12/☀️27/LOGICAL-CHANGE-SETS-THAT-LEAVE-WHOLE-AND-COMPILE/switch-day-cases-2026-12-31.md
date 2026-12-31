# 🧯️ The deliberate cases as one script (31 December)

`switch-day-cases.sh [--dry] [--stage=<name>] [--case=<name>] [--full-clocks]`, or `switch-day-cases.ts` with the pinned bun. Exit 0 only if every case is as expected. JSON in `🗑️generated/switch-day-cases[-dry][-<case>].json`.

Each case has a checkout of its own in a temporary folder: own `.git`, origin `trial-m1`, own store, switch `asked` for that origin, crates `trial-alpha`, `trial-beta`, `trial-gamma` and a TypeScript pair. The commands (`runChangeCommandV1`, `runChangeWishesV1`, `retryChangeV1`) and adapters (`guardPortsV1`) are the real ones. Swapped: the carried run, the checkout gate and the gate's clocks. A publish without a worker waits 30 s instead of 10 minutes.

## Dry run over `gate-of-change-sets-whole-CHECK-ONLY-stage`, 14:34 to 14:41

| Case | Result | Seconds | MiB |
|---|---|---|---|
| good | as expected | 13 | 137 |
| broken | as expected (stand-in log) | 30 | 157 |
| unfit-lock-before | as expected | 18 | 152 |
| lock-broken-by-set | as expected | 29 | 143 |
| edited-after-publish | as expected | 70 | 155 |
| forgotten | as expected | 12 | 166 |
| no-worker | as expected (returned after 39 s at a 30 s gate wait) | 107 | 154 |
| replaced-meanwhile | **differs** | 36 | 156 |
| member-refused | **differs** | 12 | 159 |
| command-killed | as expected | 24 | 158 |

## Faults in the gate's texts (stages not changed)

Line numbers are those of the check-only stage, `🤝️shared-worktree/🧩️change-group`.

1. **The own text is lost after a replacement** (seen in the dry run). `✍️change/🟦️.ts:39` saves the bytes of every member as this machine's own before the journals are read, so a version that arrived meanwhile is recorded as own (`groupContentV1`, `🟦️.ts:243`, answers the last record). The publish is then refused rightly (`base-moved`). On `release --reason`, `dropFolderV1` (`🟦️.ts:253`) finds record and tree equal, keeps nothing and removes the group folder with the own text in it.
2. **A refused member does not hold the set** (seen). `publishV1` (`✍️change/🟦️.ts:108` to 114) never asks `journal.refused`: with a courier verdict `refused` for one member, `publish` answers 0 and releases both. Whether the sync program itself keeps a set whole cannot be tried here.

## The three real runs

| Case | Worker | Time (inferred from the first real run: 28.5 s for transfer and answer) | Memory |
|---|---|---|---|
| good | one slot, any free worker | about 2 minutes | 1,536 MB on the worker, about 150 MiB here |
| broken | one slot | about 2 minutes | the same |
| lock-broken-by-set | **none** | about 30 s | the lock is judged by reading before any worker is asked (run dry) |

**`cargo carried` does not work from a foreign root and store** (read): the session takes endpoint and credential from the workspace's fleet facts (`openOffloadSessionV1`), and the worker records are read from that root's store, which has none. The script therefore gives the real carried run this checkout as root for the transport alone, with `g1-server` avoided. The source is the folder laid from the trial checkout. Nothing is written into the live tree or a journal; the source blobs do go into the fleet's content store, and the send ledger and memo into `.cache` here. **This real path has not been run.**

Not covered: the tool check (no last good tools in a trial checkout), the TypeScript pair on a real worker, the sync program, the guard of mode `hold`.

## First try on a real worker, 17:49 to 17:57: no result, not the gate's fault
- Good case, stage gate-mended-joint-CHECK-ONLY, one-job pass for g1-m17, "any" worker.
- 17:50:14: the pass was taken and g1-m17 chosen, but refused for memory (851 of 1,536 MB free; remote-exec's record). Then the job went into the general queue **without** the pass, where every worker is marked, so it could never start. Ended by hand at 17:57:27.
- **"Any" uses a pass for the first try only.** For the gate itself this does not matter: in daily use it has no pass.
- **To look at in the gate:** while the job waited, the author got nothing to see for more than seven minutes. "No worker free, the set stays" should be said before the ten minutes are over.
- Repeated after the release build, on remote-exec's word.

## Second try, 18:50 to 18:52: refused by g1-m17 within seconds
- Pass taken, job seen running at 18:50:17, refused at 18:50:30, then in the queue without a pass. Cancelled at 18:52:04. Memory was free (4,836 MB grantable), so another reason; asked remote-exec.
- **For the gate:** the refusal and its reason exist in the scheduler, but the author sees nothing of them. `publish` should show "g1-m17 refused: <reason>, waiting for another worker" while it waits.

## Passed on a real worker, 18:53 to 18:56 (g1-m17, stage gate-mended-joint-CHECK-ONLY 5fc43fdc…)
| Case | Seen | Seconds | MiB on the hub |
|---|---|---|---|
| good | exit 0, the set left, one carried check of trial-alpha and trial-beta | 35 | 283 |
| broken | exit 1, "alpha/src/extra.rs breaks the build: E0308: line 2: mismatched types", nothing left, no wish left for the loop | 15.7 | 324 |
- The second try had been refused with "implementation-behind": new text had landed on the hub at 18:42, and g1-m17 finished sealing 18 s after the refusal (remote-exec's log).
- Trial area with two tiny crates; a real set on live is the next step.

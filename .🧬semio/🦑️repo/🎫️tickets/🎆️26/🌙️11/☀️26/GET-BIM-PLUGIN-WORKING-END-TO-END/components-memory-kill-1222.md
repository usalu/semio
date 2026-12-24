# Memory kill of `components describe bim`, 2026-12-22 15:29:42

Read-only diagnosis. No code changed, nothing run or stopped.

## What happened

Records: `~/Library/Caches/semio/host-capacity/warden/cancelled/{42574,57431}.*.json`, `.cache/f/runs/20261222T232832337Z-57283-nl3rc6/`.

- Host: 16384 MB, 10047 MB compressed (61 %, danger ceiling 60 %), 1912 MB available, pressure critical.
- pid 57431 was `repo test-file`, not the BIM build: `bun .../build/🚪️door/📜️script.ts repo test-file`, parent 57283, then the fleet sidecar `agent` (30986). It held 4724 MB (its whole tree) on a 768 MB grant. Its run record says exit 0 after 71 s, ending as the cancel arrived.
- pid 42574 was `components describe bim`: 793 MB on 768 MB, after about 2000 s. It was cancelled 0.7 s before 57431.

Not found: which test file 57431 ran and which process in its tree held the memory. The run record and output carry no arguments and no test lines, and the warden records only the tree total.

## `components describe` does not show growth per unit

- `[cargo-provenance] reading build records: 1 file operation(s), 0 of N bytes` is a progress line per read. It does not show retained memory.
- Sampled memory of the second attempt (pid 65085, 20 s interval): 481, 416, 327, 257, 148, 456 MB. No upward trend. The samples can miss short peaks.
- The first attempt read 793 MB at the kill, 25 MB over the fixed `script` grant of 768 MB (`🏗️build/🔣️policy.json`).

## Why the small build was cancelled too (inferred from the code, not reproduced)

`🌡️host-capacity/🛡️warden/🪓️memory-safety/🟦️.ts`, `decideHostMemorySafetyV1`:

- The deficit was about 1855 MB (10047 compressed - 8192 guard line). Cancelling 57431 alone (4724 MB) covers it.
- Victims are sorted by grant tier, then `driver` (a subject that has subjects below it) last, and only then by the megabytes beyond the grant.
- 25 MB over the grant puts a non-driver in the same tier as a job 3956 MB over. If 57431 was a driver, the 793 MB build sorts first, does not cover the deficit, and 57431 is cancelled next. This matches the order of the two alarms. The `driver` flag of that tick is not recorded.
- The tolerance of `grantOverMinimumMegabytes` (512) / `grantOverBasisPoints` (2500) applies to drivers only.

Possible change, for the owner of the warden law: apply the same tolerance to non-drivers, or skip a victim when a later one over its grant covers the deficit by itself. Not made: it changes a safety law with many recorded cases, and the warden restarts itself when its source changes, so the edit would replace the warden during the running build.

## For the running build

- Start no heavy tests or builds on this machine until it ends.
- No setting that was verified raises the grant of an already running process.
- The running command uses its sealed snapshot. A source or policy change reaches the next command started, except the warden, which restarts itself.

# 🧱️ The hub's Rust partition: orders A, B, C (28 December, evening)

Continues `rust-partition-plan.md`. The step on the real partition is the main session's.

| Item | State |
| --- | --- |
| `partition-use`, `foreign-root`, `partition-move-guard`, `partition-delete-guard`, `reclaim-stamp-root` | live (compared by file at 20:05; files that differ were changed further on live) |
| the same, used by the running roles | not checked |
| A `rust-partition-birth-stage` (6 new files) | first run 21:16: birth with 48 GiB, content back with the same inodes and links, opened again; red because the empty shell of `r` was set aside as `birth-…`; repaired (`rmdir` of the empty shell), second run queued |
| B `cargo-stores-stage` (after `overlay-collector-stage`) | rebased and extended; Python oracle agrees on 11 cases; TypeScript and Rust not run |
| C `rust-folder-not-whole-emergency-stage` | written; sandbox run queued. Takes effect with mesh version 41 or later (live: 39); join it into `mesh-41-stage` |

## Where this differs from the plan

- **A is a script** (`repo <…>/📥️opening/🌱️birth/📜️script.ts birth rust --capacity=48`), not a word of `repo cache`: a new word needs a native binary. It refuses unless the partition is empty and `partitionUseV1` answers `free`; it moves nothing.
- **B asks for the backing `fixed.dir`,** not only for "a receipt without a mount": a detached image also has a receipt and no mount, and what lies below it must not be collected as a plain store.
- **C keeps the image case.** An image returns its blocks only as a whole, so a worker short of disk still needs it. A folder, or the bare `m` the hub has now, is never taken whole. Agreed by the main session at 20:15.

## Until C is live on the hub

The installed mesh may still set aside an unheld `.cache/b/r` when the hub falls below the hard floor (24 GiB). Free at 19:48: 45.8 GiB.
- C sits on top of mesh 41 now: `rust-folder-not-whole-on-41-stage` (four files, for worker-readiness to join; its test has not run).
- C, supervised run 29 December 00:41 on mesh 41: 17 green (the new test among them), 1 red. The red one asks the real `hdiutil`, which the sandbox refuses; it says nothing about 41. A second run needs a stand-in in that test and the main session's yes.

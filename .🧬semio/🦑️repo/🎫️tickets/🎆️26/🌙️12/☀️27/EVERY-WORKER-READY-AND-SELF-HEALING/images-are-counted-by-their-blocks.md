# 💽️ Images are counted by their blocks

Stage `images-are-counted-by-their-blocks-stage` (prepared, not landed). Red check `images-are-counted-by-their-blocks-red-CHECK-ONLY-stage`, never land.

## What changed

- The census counts `blocks*512` per file on macOS and Linux; on Windows, or without a block count, the size rounded up to the cluster as before. `bytes` stays the logical size. Symlinks count 0.
- Preallocation checked on this hub (APFS, `F_PREALLOCATE`): size 4096 held 16,781,312 bytes, and size 64 MiB after `ftruncate` still held 16,781,312. Blocks may be above or below the size; both are counted as held.
- New census option `stat` (test port), `blockBytes` 512 in the policy, meaning of `allocatedBytes` written into the schema (EN, DE). No new user-facing text, no new library.
- The CAS rule `casSpaceTakenV1` is not reused: it counts the size for a file with content and no block, which would give a holes-only image its full size.

## Files

Below `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🧱️partition-census/`: `🟦️.ts`, `🧬️schema/🔣️.json`, `🧪️tests/🟦️.ts`, `🧪️tests/🧮️blocks.json` (new), `🧪️tests/🐍️blocks.py` (new).

`stage-reach.py`: clean (contract 0, rust 0, native 0, worktree 0); it asks for two landing steps, the schema first, then the program.

## Readers of `allocatedBytes`

- `🚢️fleet-status/💽️worker-disk/🟦️.ts` and `🩺️workers/🪪️enrichment/🦀️.rs` (`imagesBytes`, `largest`): no change needed, they get truer numbers. Neither relies on the old meaning.
- `🎯️placement/💽️free-disk/🟦️.ts`: reads only the volume's free bytes through the worker-disk reader; unaffected.
- `📐️elastic` `workingSetBytesV1` uses the logical `bytes`; unaffected. The `allocatedBytes` of image-slack, image compaction and the fleet bench are other records.
- `🤝️shared-worktree/👷️worker-status/💽️storage/🟨️.mjs` `readFleetStorageDetailV1` (machine list) sums `row.bytes`, not `allocatedBytes`: it still counts a sparse image at its maximum. Not changed.

## Tests

PENDING

## Open doubts

- A partition with a mounted image is still counted twice: the backing `fixed.dmg` and the files inside the mounted `m/`. So a partition's total and "largest consumer" can be up to about twice the real disk use. Not changed here; the fix would be to leave a mounted volume out of the partition's `allocatedBytes`.
- APFS clones and hard links count once per path.
- Not run: type checks, builds, suites, a Windows or Linux run, the Rust reader's tests, a live census of a real worker.
- `du -k` reads the same kernel block count; it checks the census's use of it, not the file system.

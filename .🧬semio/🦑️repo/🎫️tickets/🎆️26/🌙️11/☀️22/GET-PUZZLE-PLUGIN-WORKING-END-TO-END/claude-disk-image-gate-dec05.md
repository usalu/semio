# Disk Image Gate Blocked Every Heavy Build (2026-12-05)

## Symptom

`repo capacity status` reported every cache image at `168 B free of 168 B` (rust), `166 B` (dependencies, graph, products), `164 B` (tools), level hard. Every Cargo admission waited the full 1,800 s for a reclaim that could free nothing, and the warden ran `repo-cache-reset:cache-grow-rust` for 5.7 h without effect. Both Puzzle builds (WASIp2, browser) were stuck before the first compiler start.

## Root cause

`measureDiskImageFactsV1` in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🔌️real/🟦️.ts` took `stat(<partition>/<backing file>).size` as the image capacity. That is only right for the `mounted-image` backend (`fixed.dmg`, a sparse image). On Linux, the selected backend is `directory-partition`, whose backing `fixed.dir` is a ~168-byte JSON anchor. Capacity therefore became 168 bytes, and free space was clamped to it.

## Fix

The default size port now reads the backing file size only when `nativeStorageMountedAtV1(directory)` reports a mounted-volume backend. Otherwise it falls back to the partition's declared capacity from the cache budget. Measured after the fix: rust 103,080,263,680 B capacity / 98,987,073,536 B free; dependencies 38.6 GB / 12.8 GB; graph 10.7 / 10.2 GB; products 33.3 / 32.6 GB; tools 8.6 / 4.1 GB.

Regression test: `a directory partition is judged by its declared capacity, never by the byte size of its fixed.dir anchor` in `🧹️disk-watermark/🧪️tests/🟦️.ts`.

Processes started before the fix keep the old code; the Puzzle builds were restarted.

## Inode exhaustion (same day)

Both fresh Puzzle builds died at 20:12 with `No space left on device` while 98 GB of bytes were free: inodes were exhausted. Recovery: the untracked, ignored, month-old test scratch under `.🧬semio/🦑️repo/⚡️cache/tests` (`settle-*`, `one-*`, `steady-*`, `ia`, ~690k inodes, newest file before 2026-11-20, no open handles) was deleted, raising free inodes from ~11k to 740k.

Within 30 minutes free inodes fell back to ~257k. The main consumer is the managed source snapshot store `~/.l/5f78/s`. Every `repo run` / `repo test-file` that needs a fresh lane clones the whole tree into `repo-<n>` (receipt of `repo-2`: 183,267 files copied in 332 s). Lanes `repo`, `repo-2` and `repo-3` persist side by side. On ext4 each clone costs one inode per file, so three lanes are about 0.55M inodes. Neither the byte watermarks nor admission see this. Inode watermarks for admission are being added (see [claude-inode-watermark-dec05.md](claude-inode-watermark-dec05.md)). Lane retention and inode-cheap snapshots (hardlinks for content-addressed immutable files, or retiring idle lanes) belong to the shared-worktree snapshot owners.

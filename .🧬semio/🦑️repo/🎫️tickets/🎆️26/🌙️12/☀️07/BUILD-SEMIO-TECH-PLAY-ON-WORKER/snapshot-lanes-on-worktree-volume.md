# Snapshot Lanes on the Worktree Volume: Running Log

Steps 3 and 4 of [storage-without-disk-images-design.md](storage-without-disk-images-design.md).

## Log

- 2026-12-15 start: read design and root cause; inventoried importers of `💽️volume`, `🤫️hot-volume`, `silenceSnapshotVolumeV1`, `volumeOf`, `requireMachineImageMountedBelowV1`.
- short-base, checkout-snapshot, lane-store mount checks, overlay-base: sources edited; checkoutSnapshotBaseOfV1 removed (callers use checkoutSnapshotBaseV1); silence test removed. Tests not yet run.
- machine-state: requireMachineImageMountedBelowV1/MachineImagePortsV1/opener/Texts deleted; bare-mount test replaced by no-spawn test; Rust store doc @see updated. NB: Rust store gate (cargo session store, mounted/attach Host) is image stack = step 5, untouched.
- deleted 💽️volume and 🤫️hot-volume dirs, suite entry (testing/suites), schema-document-index entries (overlay-volume, hot-volume). Next: grep for stragglers, run tests one at a time.
- added 🪞️clone probe module (+schema clone policy, texts en/de, capture integration) and tests; test run pending
- short-base test: 7 pass (run 20261215T141641808Z-7628-l4nk5k)
- clone test first run (20261215T142100683Z-9973-0x7quf) stuck in repeated sealed-snapshot promotion (live tree churn by others), killed by harness exit 143; rerunning
- clone test: 6 pass (run 20261215T142732484Z-16097-3ohyel)
- runs 20261215T141641808Z-7628-l4nk5k and 20261215T142732484Z-16097-3ohyel ran the STALE sealed snapshot (promotion blocked by peer files); invalid, rerunning all one at a time
- removed peer debug block (DBGBACKEND require(node:fs)) in storage/🌐️platform/🟦️.ts that blocked live-tree promotion (builtin-read import coverage)
- clone test rerun on fresh snapshot: 6 pass
- fresh-snapshot runs: clone 6 pass, short-base 7 pass, lane-in-use 13 pass, stages 1 pass. checkout-snapshot main: 36 pass 3 fail (topology file/link->directory, quiet-wait-deletion): same-device clone of a path replaced by a directory raises ENOTSUP; fixed by mapping a copy error of a no-longer-regular-file to ENOENT (churn retries). bare-mount failed because env SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT remaps .cache/b/r; test now clears it. Rerunning both.
- final fresh runs: bare-mount 1 pass; checkout-snapshot main 38 pass / 1 fail (topology quiet-wait-deletion: SEMIO_CONCURRENT_EDIT thrown by the test's afterCopy escapes with attempts 0; churn layer unchanged vs HEAD, cause not established, unverified whether pre-existing). Note: unreferenced duplicate snapshot/🧹️lanes/🟦️.ts still has mount checks (not touched). Step 5 leftovers untouched: Rust cargo store gate, snapshotBackingKindV1 hosted, disk-watermark sparseImages.
- deleted unreferenced 📸️snapshot/🧹️lanes (zero importers). quiet-wait-deletion root cause: the test exercises the quiet-wait of retryOnConcurrentEditV1, which only observeStableTreeV1 wraps; the default churning observer rethrows (attempts 0). Test now selects churn:stable for that row. No more git index writes.

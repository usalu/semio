# Rust shard leak (2026-11-27)

## Root causes
1. **Birth order was create, mount, log.** `ensureNativeImageShardV1` created `s/<id>/fixed.dmg` and only wrote the `born` ledger line after attach. A cancel (exit 75 from a live-edit restart, SIGTERM) or a crash between those steps left a directory with no ledger line (p8a43f7). `repairNativeImageShardsV1` and gc only look at ledger lines, so nothing ever found it.
2. **A failed or cancelled birth did not clean up.** When `check()` threw after `create` or `attach`, the image stayed and the ledger was left as it was (born without retired: p5f6036, pb01f5a, pbf93e0, p30f77e).
3. **`retireIdleLaneImagesV1` skips unmounted shards whose base exists.** `attach` does `mkdir` on the mount point before mounting, so a shard whose attach was cancelled has `base` present, is unmounted and has no metadata. The rule `exists(base)&&(!attached||...)` then skips it permanently.
4. **Why the image was 16 GiB on disk.** `hdiutil create -size 16384m -format UDRW` allocates the whole file on this APFS volume. I measured this with a scratch 4 GiB image: `du` reported 4 GiB, as did `ls`. Creating at 256m and then running `hdiutil resize -size 4096m` gave an apparent size of 4 GiB and 256 MiB on disk. The shard lifecycle created at the full capacity, whereas the home image already used the sparse module (initial extent of 64 MiB, then resize). So every cancelled birth cost its full capacity on disk. The images that are alive and mounted now show 350-370 MiB on disk for 16 GiB apparent. I could not reproduce the original p8a43f7 because it is gone.

## Changes
- `🍎️image/🧩️shard/🟦️.ts`
  - Birth order is now ledger (`born`), then create, then attach.
  - A failed or cancelled birth detaches and removes the shard, appends `retired` and rethrows. If that cleanup itself fails, the `born` line stays for gc.
  - `create` now makes the image at its initial extent (64 MiB, via the sparse module) and stretches it to the capacity with `hdiutil resize`, with the status-35 retry. It stays sparse.
  - The lock-free "existing" path attaches only when the image file exists. Otherwise it goes through the lock, so it waits for a birth in progress.
  - New `reclaimLeakedNativeImageShardsV1`. Inside the ledger lock it retires every logged shard that is unmounted and not held, and removes shard directories that are not live (never logged, or retired but left behind). It appends no ledger line for those, because `retired` for an unknown id would break the fold. Mounted or held shards are never touched.
  - New `nativeImageShardImagePresentV1`.
- `📦️packages/🟦️typescript/.../🧩️shard/🟦️.ts`: re-exports both.
- `🛍️products/🦑️repo/.../🏊️pool/🧩️image/🟦️.ts`: new `reclaimLeakedLaneImagesV1`. Its guard takes the lane claim, checks `laneLiveV1` (owner alive) and `holders`, and skips reserved lanes.
- `🏊️pool/🟦️.ts` and `🏊️pool/🎯️product/🟦️.ts`: run it after `repairLaneImagesV1` on every acquisition. The order matters, because repair first remounts the shards of a reboot.
- `🦀️cargo/🗃️unit-cache/📜️script.ts`: `repo cache gc` (including `--single-flight` and `--watch`) runs it first.

I did not retire the shard when a lane is released. Shards are meant to survive a lane's reuse, because that is what keeps the incremental state warm. The cancel and exit cases are covered by the birth cleanup, and a SIGKILL is covered by the reclaim.

## Tests
- Shard tests (`🧩️shard/🧪️tests/🟦️.ts`), 30 pass:
  - birth is logged before create, with the ledger order cross-checked by an independent Python reader;
  - a failed create or attach leaves born plus retired;
  - the sparse create calls `create -size 64m` and then `resize -size 16384m`;
  - the reclaim covers dead, held, unlogged and retired-leftover shards.
  - The real macOS test now expects exact GiB filesystem sizes: after the stretch each shard reports 1 GiB instead of 1 GiB minus 40960 bytes.
- Lane image tests (`🏊️pool/🧩️image/🧪️tests/🟦️.ts`), 18 pass. The new test covers unmounted shards, a claimed lane, a reserved lane, a mounted lane and an unlogged directory.
- Also green: growth tests (13), pool admission (9), pool-model (6).
- I ran no release builds, no cargo and no `repo cache gc`. `components describe` processes were alive throughout.

## Note
The ledger currently lists q7d9e0d, q4b826f and qbe7eb6 as born. They are mounted lanes, so they are not leaks.

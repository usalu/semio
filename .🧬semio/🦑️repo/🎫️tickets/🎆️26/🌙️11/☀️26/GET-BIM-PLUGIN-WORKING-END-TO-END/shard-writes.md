# Shard writes: `w`, `cargo` and `sealed` refused every write

## Root cause

Neither a corrupt image nor a bad resize. The images were consistent:

- `hdiutil imageinfo`: raw UDRW, CRawDiskImage, GPT with one APFS partition. The partition length equals the container ceiling (`w`: 62504880 sectors = 32002498560 B). There was no quota or reserve (`CapacityQuota` 0, `CapacityReserve` 0), no snapshot and no read-only flag.
- `diskutil apfs list`: 28.2 GB not allocated inside, yet `statfs` reported 0 available and 0 free inodes.
- `hdiutil info`: all three were attached with `diskutil image attach --nobrowse --mountOptions owners --mountPoint`, as the shard lifecycle does.

macOS caps what a sparse-backed APFS image reports as available at `host free - (declared size - blocks the host really holds)`. That is the "clamp" the relief schema already describes. Evidence at 17:05, with 24 GiB free on the host volume:

| image | declared | host blocks | unbacked | result |
|---|---|---|---|---|
| `w` | 32.2 GB | 4.7 GB | 27.5 GB (25.6 GiB) | 0 available |
| `cargo` | 32.2 GB | 2.4 GB | 29.8 GB (27.8 GiB) | 0 available |
| `sealed` | 27.9 GB | 0.8 GB | 27.1 GB (25.2 GiB) | 0 available |
| lane `p7c9473` | 34.6 GB | 33.1 GB | 1.5 GB | 3 GiB available (inside free) |
| home `m` | | | | 24 available |

Every image whose unbacked part exceeds the host's free bytes reports 0 and answers every write with `ENOSPC`. Writing more blocks does not help, because host free falls by as much as the unbacked part does. Writes work again only when host free exceeds the unbacked part. `w` and `cargo` were born at about 30 GiB on 2026-11-27 morning, when the host had 45 GiB free. Host free then fell (11 to 46 GiB during the day), and the clamp followed.

Why it was not repaired:

- `retireClampedLaneImagesV1` handled only lane shards (`root 0`), and it retired the whole image. That loses the content, and `w`, `sealed` and `cargo` are permanent.
- Nothing probed a shard before a build. The failure surfaced as `clang: unable to make temporary file` at link time.
- A detached `fleet-upload` worker (pid 31893, started 20 minutes earlier by a build script) kept its working directory inside `cargo/home/registry/src/...`. That kept the `cargo` image busy and would have made any detach or shrink wait forever.

Online shrinking (`diskutil apfs resizeContainer` on the mounted volume) cannot work while clamped: it needs to freeze the volume, which needs a write (`could not freeze volume: No space left on device`).

## Restored now (content kept)

Run by hand, because the shard lifecycle did not yet have a shrink path. The `repo cache` commands have no shard operation.

- `pgrep -fl "repo cargo"` showed nothing, and `lsof` showed no open file on `w` or `sealed`.
- For each of `w`, `cargo`, `sealed`:
  1. `diskutil unmount force`. Plain unmount reported "busy" five times with no visible holder.
  2. `diskutil apfs resizeContainer <container> 16g`, offline. The fsck passed and the partition was shrunk.
  3. `diskutil eject` of the whole image.
  4. `diskutil image resize --size 18g` to match the file to the partition.
  5. `diskutil image attach --nobrowse --mountOptions owners --mountPoint <same path>`.
- Contents are intact (`w` 3.7 GB incl. spill store, `cargo` home/registry, `sealed` modules). The three declare about 16.7 GiB each.
- Ledger: `shrunk` events appended with `🧰️…/🧩️shard` `appendNativeImageShardEventV1` and the three `shard.json` receipts written (ticket script `shard-writes-ledger.ts`; the ledger before is `🗑️generated/shards-before.jsonl`).
- I did not kill pid 31893. Its working directory is on the `cargo` mount, so the force unmount left it with a stale directory; it keeps running from absolute paths.
- `repo cargo --store=shared --configuration=prototype -- locate-project` passes through the new launcher check.

`df -g` after the fix, 17:10:

```
Filesystem    1G-blocks Used Available Capacity iused     ifree %iused  Mounted on
/dev/disk13s1        31    1        30     4%   74115 323542480    0%   .cache/b/r/m
/dev/disk29s1        16    2        14    15%    3179 147832920    0%   .cache/b/r/m/u/w
/dev/disk31s1        16    1        14    12%   91268 153128680    0%   .cache/b/r/m/cargo
/dev/disk33s1        16    0        16     3%   63050 168621480    0%   .cache/b/r/m/u/sealed
/dev/disk27s1        32   24         7    76%   78631  82579960    0%   .cache/b/r/m/u/l/p7c9473
/dev/disk3s5        228  147        55    73%                       /System/Volumes/Data (host)
```

`dd if=/dev/zero of=u/w/probe.bin bs=1m count=200` succeeds (200 MiB at 3.9 GB/s).

## Code fix (cannot recur, and detected before a build)

All names are `…V1`. Schema first, then code, an independent Python oracle and tests.

1. **Relief rule, `🪫️relief`** (framework):
   - `nativeImageShrinkV1`: pure rule. A clamped image shrinks to `max(sized capacity, 2 x used)`, aligned, and only if that saves at least one alignment step. It keeps the content, unlike the whole re-creation of `nativeImageRightSizeV1`.
   - `probeNativeImageWritesV1`: one synced 64 KiB write plus removal below the mount, with `statfs`. It answers the error code, never throws, and takes an injectable io.
   - `NativeImageWritesRefusedErrorV1` and `nativeImageWritesRefusedTextV1`: typed `ENOSPC` refusal with English and German texts. Schema messages `writesRefused` and `shrunk` (en, de).
   - Schema: definition `Shrink` and corpus `shrink`. Oracle `🐍️.py` `shrink`. Corpus rows in `🔣️.json`.
2. **Shard rule, `🧩️shard`**:
   - New ledger event `shrunk` (schema `Event`, type `NativeImageShardShrunkEventV1`), folded so that it only lowers the capacity.
   - The lifecycle method `grow` is renamed `resize`. It was already `hdiutil resize -size`, which also shrinks the APFS container of a detached image (verified in a scratch image).
3. **Growth, `🪜️growth`**:
   - `shrinkNativeImageShardPlannedV1`: only detached platforms. It decides from the clamp and the relief rule, takes the lease and counts holders. A held or busy image answers `wait` and nothing changes. It resizes, remounts whatever happens, and logs `shrunk` only afterwards.
4. **Library, `🧵️lane/🏊️pool/🧩️image`**:
   - `repairRefusingShardsV1`: probes every mounted shard of every root (lanes, `w`, `sealed`, `cargo`). Only a shard that refuses or reports under the 2 GiB floor is measured. A clamped shard (room inside, nothing reported) is shrunk in place. A really full shard is left to the existing full-image relief.
   - `requireShardsWritableV1`: reports each shrink and throws `NativeImageWritesRefusedErrorV1` for a shard that still refuses, for example because a build holds it.
5. **`repo cargo`, launcher**:
   - `requireShardsWritableV1` runs before the host-critical check and before any compiler, for every request. A healthy root costs about 40 ms (measured).
6. **Daemon cwd, `🛰️fleet/📤️uploader`**:
   - New `uploaderSpawnOptionsV1`. The detached upload worker now starts in the cache root, not in the build script's directory, so it can no longer pin a mounted image.
7. Re-exports of the public packages entries `🪫️relief` and `🧩️shard` are explicit.

## Tests (`SEMIO_LANGUAGE=en repo test-file`, logs in `🗑️generated/shard-writes-*.log`)

- relief `🧪️tests/🟦️.ts`: 13 pass (shrink equals oracle and corpus; probe on a real temp directory and on a failing io; typed bilingual refusal; messages).
- growth `🧪️tests/🟦️.ts`: 13 pass. This includes a fake-lifecycle shrink (healthy stays, held and busy wait, shrunk and logged only after) and a **real macOS image** shrunk from 3 GiB to 1 GiB with its file, mount and receipt intact and writable afterwards.
- shard `🧪️tests/🟦️.ts`: 27 pass (renamed lifecycle method).
- lane image `🧪️tests/🟦️.ts`: 17 pass, new test "a shard the host clamps is shrunk in place before a build…". It covers `w` shrunk, a held `sealed` refused with the typed English and German message, a really full lane and a healthy lane left alone, and the held image shrunk once released.
- uploader `🧪️tests/🟦️.ts`: 14 pass (new test: the spawn options use the cache root).
- admission `🚦️admission/🟦️.ts`: 9 pass (fake lifecycle renamed).
- Not re-run: the other `unit-cache` suites.

## Changed files

Framework `🧰️framework/🔨️modules/🏃️process/`:

- `📦️artifacts/🏗️native-build/💾️storage/🍎️image/🪫️relief/` `🟦️.ts`, `🧬️schema/🔣️.json`, `🧪️tests/🟦️.ts`, `🧪️tests/🐍️.py`, `🧪️tests/🔣️.json`
- `…/🍎️image/🧩️shard/` `🟦️.ts`, `🧬️schema/🔣️.json`, `🧪️tests/🟦️.ts`
- `…/🍎️image/🪜️growth/` `🟦️.ts`, `🧪️tests/🟦️.ts`
- `📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🪫️relief/🟦️.ts` and `…/🧩️shard/🟦️.ts`

Library `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/`:

- `⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧩️image/🟦️.ts` and `🧪️tests/🟦️.ts`
- `⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧪️tests/🚦️admission/🟦️.ts` (fake lifecycle `resize`)
- `⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/📤️uploader/🟦️.ts` and `🧪️tests/🟦️.ts`
- `🏃️process/🦀️cargo/🚪️launcher/🟦️.ts`

Ticket: `shard-writes.md`, `shard-writes-ledger.ts`, `shard-writes-probe.ts`; logs and `shards-before.jsonl` in `🗑️generated/` (kept).

State outside the repo files: `.cache/b/r/s/{w,cargo,sealed}/fixed.dmg` shrunk, `.cache/b/r/shards.jsonl` (3 `shrunk` events) and the three `shard.json` receipts.

## Open

- Pid 31893 (a `fleet-upload` worker) is still alive with a stale working directory on `cargo`. It is harmless, and a restart picks up the new spawn options.
- The clamp depends on host free bytes. A shard that is shrunk to its sized capacity (8 or 16 GiB) is safe while host free exceeds its unbacked part (about 12 GiB at present). If host free drops below that, the next `repo cargo` repairs it, or refuses with the typed message when a build holds the image.
- `retireClampedLaneImagesV1` still re-creates lane images whole. A shrink preserves more, so it could replace it. I did not change that.

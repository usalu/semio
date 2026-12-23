# Unit outputs as clones instead of copies

2026-12-22.

## Finding

Lane `p579a3`: 6.19 GB allocated, of which 5.44 GB (4714 files over 64 KiB) had the same bytes as a store object but their own blocks (`getattrlist` clone id and private size), 0.32 GB (217 files) were already shared.

Cause: `publishUnitV1` read each output into memory and wrote it into the store (`putCasObjectSyncV1`). Restores on a hit already used `COPYFILE_FICLONE`.

Runtime behaviour measured here:

| Call | Bun 1.4.2 | Node 24 |
|---|---|---|
| `copyFileSync` without flag or with `FICLONE`, over 128 KiB | clone | copy |
| the same, 100 000 bytes and smaller | copy | copy |
| `COPYFILE_FICLONE_FORCE` | clone | `ENOSYS` |

## Every place where unit outputs move (unit cache)

| Path | Before | Now |
|---|---|---|
| publish of a rustc unit (lane to store) | written copy | clone |
| publish of a build-script run, unchanged files | written copy | clone |
| spill folder (store refused the write) | written copy | clone |
| dep-info, stdout, stderr, templated files | written | written (bytes differ from the lane file) |
| restore of a rustc unit on a hit | `FICLONE` (copy at small sizes) | clone |
| restore of a build-script run | the same | clone |
| Cargo's names inside a lane (`linkCargoNameV1`) | hard link, copy as fallback | unchanged |
| canonical adoption (`replaceFileV1`) | `copyFileSync` (Bun clones large files) | unchanged |
| remote download (`installFleetUnitV1`) | network bytes written once into the store, lane is restored from it | unchanged |
| upload spool | job JSON only, objects are read from the store | unchanged |
| published native deliverable | `copyFileSync` (Bun clones large files) | unchanged |
| move of a cache key into an image (`moveRelayoutTreeV1`) | copy then delete | unchanged, other volume |

"Clone" is `cloneOrCopyFileSyncV1`: `COPYFILE_FICLONE_FORCE`, a plain copy when that fails (ext4, NTFS, other volume, Node on macOS). The wrapper runs under Bun.

## Volumes

Lanes (`.cache/b/r/m/u/l`) and the store (`~/.cache/semio/cas`) are both on `/dev/disk3s5`. The images mounted at `~/Library/Caches/semio/state/3f08bbea/b/{l,o,t,g}/m` are separate volumes: a lane placed in one cannot clone to this store. Then both need one volume (lanes stay outside the image, or `SEMIO_CAS_ROOT` points into the same image).

## Existing duplicates

No supported command reaches them. `repo cache dedupe` covers only `bazel/outputs`, `bazel/workspaces` and `vite`. `repo cache cas adopt` covers `bun-cache`, `tool-downloads`, `bazel-cas` and `tool-installs`, not the lanes. Adding the lanes there is not safe as it stands: it skips files with two names (the lane's Cargo names are hard links) and restores times with millisecond precision, while Cargo compares finer times. The duplicates disappear when the old lane is deleted.

## Effect

- Takes effect with the next `repo cargo` start. The running check (pid 53486, started 21:44) uses the wrapper sealed at 21:44 and is not affected.
- Expected saving: what the lane and the store both held, here about 5.4 GB per lane of this size.
- Deleting a lane now frees little while the store keeps the objects, and evicting a store object frees little while a lane holds it.
- The store's accounting and `repo cache status` still count both sides in full, so reported sizes overstate the disk use and the capacity eviction may evict more than it needs to.

## Files

- `🏗️build/🗄️cas/🗃️store/🔁️sync/🟦️.ts`: `cloneOrCopyFileSyncV1`, `putCasFileSyncV1`
- `⚡️caching/🦀️cargo/🗃️unit-cache/💾️store/🟦️.ts`: publish, spill and both restores use them
- `⚡️caching/🦀️cargo/🗃️unit-cache/💾️store/🧪️tests/🪞️clone-publish/{🟦️.ts,🔣️.json,🐍️.py}`

## Not verified

- The new test file was not run through `bun test`. A scratch script with small files ran the changed modules: clone ids equal for store objects, mode 0444, lane files unchanged, spill publishes, restore writes mode 0644 and a fresh time, both wrapper entry modules load.
- No real build has published with the change. Linux and Windows fallbacks were not run.

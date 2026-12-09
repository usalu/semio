# OPS3: why `repo cargo` still logs "12.52 GiB free, below the 16 GiB" (12/06 17:55)

Verdict: no formula bug in live. The 12.52 GiB reading comes from a stale code copy that lacks OPS2a. No stage queued; nothing to land.

## Evidence (all measured now)
- Live code (`cas/🌡️partition/🟦️.ts`, OPS2a in the working tree, git index `M`): `measureCasPartitionV1(~/.cache/semio/cas)` gives freeBytes 76.85 GB = the volume's own free (73 GiB in `df -g`), host free 43.75 GB, host reserve 74 GiB. So a host below its reserve does not bind a fully allocated image.
- The same function from the copy that CW1's cargo runs execute (`~/.l/beab/s/repo`, receipt liveRoot `~/semio-wave-sp/1206/CW1/ov/e`, built 16:34, lane `1e06/s/repo-2`) gives freeBytes 13,439,995,084 = 12.52 GiB = the inner reserve, with ownedVolume.freeBytes 79.3 GB. That copy and `ov/e` have 0 hits for `allocated` in the partition file; `~/.l/3f08/s/repo` (the real main snapshot, 14:10) has 7. Logs: `🗑️generated/CW1/cargo10.txt` (14:33) and `cargo17.txt` (17:42) show the 12.52 lines and the stack paths point into the stale `1e06`/`beab` copies.
- `git show HEAD:<partition file>` has no `allocated` either (HEAD is the 03:39 commit; OPS2a is only in the worktree and index). Any overlay or snapshot cut from HEAD, or from a base older than OPS2a, brings the collapse back: host 40 GiB < 74.1 GiB reserve => `max(0,..)=0` => free == inner reserve 12.517 GiB.

## Image kinds (real probes)
- `cas.dmg`: `hdiutil imageinfo` => CRawDiskImage, UDRW, Total Non-Empty Bytes 112,000,000,000, Total Empty Bytes 0; `stat`: size 112,000,000,000, blocks*512 = 111.96 GB (fully allocated, 104.28 of 104.31 GiB).
- `.cache/b/*/fixed.dmg` (size vs blocks*512): d 29.18 GB / 20.5 GB, g 28.99 / 3.77, l 66 MB / 13 MB, n 1.61 / 0.56, o 2.15 / 0.51, p 25.8 / 11.0, r 42.9 / 11.8, t 8.59 / 4.12: all sparse or partly allocated. `image.json` (creation metadata) holds only size/filesystemBytes/maximumPhysicalBytes, no kind flag, so the kind is derived from the allocation itself.

## Why no kind switch was added
OPS2a already is the continuous form of the requested model: slack = max(0, allocated - used), free = min(volume free, slack + max(0, host free - outer reserve) + inner reserve).
- Fully allocated: slack ~ volume free, so free = volume free (reserve is subtracted later in `casEffectiveCapBytesV1`, not here), no host term.
- Sparse or partial: slack small, the host term stays. A binary flag would mis-model a half-allocated image (fixture rows 2, 3, 5 cover exactly that).
- Oracle test `cas/🧪️tests/🏝️allocated` (Python `🐍️.py` computes free, reserve and cap independently; both image kinds, plus the incident row): 4 pass, 0 fail, 29 expects, with `SEMIO_TEST_PYTHON_BINARY=$(which python3)` (without it the oracle comparison is skipped).

## Fix / relief
- Rebuild `ov/e` (CW1: cp -cR from live, or `repo stage`), or re-promote the snapshot, from a tree that contains OPS2a; the archivist commit of the worktree makes HEAD carry it too. Until then every command run from `1e06`/`beab` plans with 12.52 GiB and enters disk recovery cycles, with ~73 GiB actually free.
- Not changed: live, queue, tickets.

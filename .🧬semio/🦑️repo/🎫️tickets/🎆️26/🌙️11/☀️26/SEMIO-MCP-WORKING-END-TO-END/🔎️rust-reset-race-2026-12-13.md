# Rust image reset race: state written into an unattached mount point (2026-12-13)

## Writer
The stray files in `.cache/b/r/m/u` (`ballast`, `fill.jsonl`, `retention.jsonl`, `retire.stamp`, `k/`) are the output of the native unit-cache collector `collect_once`
(`🛤️native/🚰️gc-once`) plus `relief::ensure_ballast`. It is started by `repo cache gc` for the default store `.cache/b/r/m/u`; the reset's
headroom path (`♻️reset/📈️headroom`, `reclaimRepositoryCacheV1` -> `runCasCommandV1(["gc"])`) is the likely trigger.
`sweptAt` in `retention.jsonl` is 21:38:31.8 and the volume in `fill.jsonl` is the 245 GB host disk, so it ran on the unmounted mount point.
Not found as the writer: `startUnitCacheCollectorV1` (no `gc.stamp`/`gc.log` exist).

## Root cause
`lanes::try_claim` did `create_dir_all(<root>/k)`, so the first claim of the collector (or the ledger admission, `create_dir_all(<root>/<headroom>)`)
created the cache root `u` itself inside the freshly recreated, empty mount directory `m` of an image that was not attached yet.
Every following write (retire stamp, retention, fill sample, ballast) then succeeded on the host disk.

## Fix
- `lanes::create_below_existing(directory)`: creates only the last component, only below an existing parent; otherwise `NotFound`.
- `lanes::try_claim` and the ledger admission directory use it, so nothing can create `u` (or anything above a claim directory) in an unattached mount.
  An attached image has `u` before collectors run; the collector then refuses (Running/none) instead of writing.
- Test: `claim_never_creates_the_cache_root` in `🛤️lanes/🧪️tests/🦀️.rs`.

## Open point
`Exact created Native physical identity required` comes from `exact()` in `💾️storage/🧹️cleanup/🎛️command/🟦️.ts`; the failing path is not recorded in the log
(candidates: created `fixed.dmg` size/nlink, `.cache/b/r` or `m` dev/ino). The stray writes do not change dev/ino of `r`/`m`, so they may only be a parallel symptom of the reset.
If the failure repeats after the fix, log the failing path in `exact()`.

## Unblocking
No mount at `cache/b/r`; removed `.cache/b/r/m/u`. `.cache/b/r.carry` untouched. Backups: `🗑️generated/flight67-backup/rust-reset-race/`.

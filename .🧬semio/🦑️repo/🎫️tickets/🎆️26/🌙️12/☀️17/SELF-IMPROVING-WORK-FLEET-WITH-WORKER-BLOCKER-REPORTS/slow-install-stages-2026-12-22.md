# Why repo-mcp and native take an hour (2026-12-22 12:40)

## The "nearly full" volume was a misreading

The stage-log lines `<path>: A of B, inodes C of D` are **free of total**, in MB. See `🌡️host-capacity/🧹️disk-recovery/📊️volume-facts/🟦️.ts:35`, whose header reads "disk facts (free of total, MB)".

- `.cache/b/s/m: 2034 of 2048` means the volume is almost **empty**: 2034 MB free of 2048. The same holds for `o`: 2038 free of 2047.
- The numbers are identical on every worker, so these are fresh, nearly empty images.
- The real headroom is the data volume. m07 has 23463 MB free of 233752 (10 %); m15 has 38354 free (16 %); m14 has 17529 free (7.5 %).

## What the hour is spent on

m07 and m15 are both in the `repo-mcp` stage. It is a full release compile of `⌨️cli/📦️packages/🦀️rust/Cargo.toml` (cargo release-compiler, unit ~550; "still running after 2851–3201 s").

The store's `ready-timings.json` shows how much comes from the fleet cache:

| Run | Fleet restores | Compiled locally | Duration |
|---|---|---|---|
| m11 repo-mcp 08:28 (ok) | 7 | 645 | 1917 s |
| m11 repo-mcp 10:31 (ok) | 0 | 379 | 2514 s |
| m15 native 08:17 (ok) | 215 | 1190 | 2457 s |
| m21 native 07:56 (ok) | 426 | 174 | 1267 s |
| m18 native 02:41 | 379 | 2 | — |

- Each worker recompiles the release CLI almost entirely by itself, so the fleet remote cache barely serves release units.
- Since 21:00 yesterday, 77 runs took longer than 15 min, and most of them ended stage-failed, stalled or interrupted. 9 succeeded (some of them before 06:00).
- Each landing in the CLI closure triggers this again on every worker.

## Proposal

- **Diagnose release-unit cache misses:** why release units are rarely restored from the fleet, e.g. per-machine inputs in the release unit key (paths, toolchain, sealed snapshot digest).
- **Build once per change:** one release build per change on the hub or a single worker, adopted by the others (`adoptPromotedNativeForWorkerV1` already exists for native), instead of N parallel recompiles.

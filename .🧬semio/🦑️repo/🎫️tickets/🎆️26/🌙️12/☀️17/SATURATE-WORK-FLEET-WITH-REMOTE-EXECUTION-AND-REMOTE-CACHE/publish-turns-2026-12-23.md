# Why a publish turn takes 250 s (2026-12-23, ~15:45, read only)

For the owner of the replica engine. Blockers: `g1-server-1242`, `g1-server-1352`.

## Numbers

- Only workers that publish are slow: m01 (median 264 s, max 1114 s), m14 (212 s, max 488 s), m21 (196 s), m02 (up to 327 s). m07, m10, m13, m15, m18, m20, m22 published nothing and stay under 1 s; m11, m16, m17 stay under 7 s.
- The time does not scale with the items: 2 changes took 99 s, 5 changes 268 s.
- The "5332 of 5332 items" in `activity.json` are the **apply queue** (`🏃️daemon/🦀️.rs:624`, `peak - left`), not publish items.
- Fleet journal in the store: **258 MB, 749k events**, in `origins/*/segments`. By path: 316k `.git/objects`, 219k `🧰️framework`, 131k `✏️s`, 56k tickets. By origin: m04 231k, hub 147k.
- NFS reads from the hub over 60 s: m14 5.8, m21 5.6, m02 5.0 MB/s; every other worker 0 to 1.6 MB/s. Hub out 31 MB/s on a 1 GbE link (load 33 on 10 CPUs).

## Cause (read in the code, not profiled)

`📜️engine-history/🦀️.rs` `indexed()` reads and parses **every segment of every origin** the first time a publish pass asks for the history of a path. `stored_put_paths()` reads them all again when a pass has deletions. The cache lives in `Round` (`🔄️engine-refresh/📮️publish/🦀️.rs:114`), which every `publish_paths` call creates anew. One daemon turn calls it for the window of 256 paths, again for the 200 hot paths, again for the walk chunk of 2000, and for reasserted paths.

So a turn that publishes anything reads about 258 MB several times. 5.5 MB/s over a 270 s turn is 1.5 GB, about six full reads. That matches, but the attribution of the traffic to the journal is an inference.

## Effect

The follow budget grows with the publish time and the loop applies only once per turn. A publisher therefore falls behind (m02 still had the 13:41 version of `🗜️packed/🟦️.ts` at 15:38), and publishes files together with stale or missing companions.

## Not explained

- m02 passes with content took 13 to 20 s until 14:22 and 228 to 327 s from 14:28. The journal did not grow that much in those minutes. More passes per turn after the restart or a slower share are both possible.
- No record of hub load over time, so no statement on whether landings or Rust builds make it slower. NFS per-client latency was not measured.

## Window size

A smaller window makes it worse: the cost is per pass, not per path. A larger `publishTurnPaths` would publish more per read, but it lives in the engine's schema.

## Fix for the engine owner, in order

1. Keep one history index in the replica and append only the new tail of each segment (segments are append only). Turns a 258 MB read into kilobytes.
2. Share it between `indexed()` and `stored_put_paths()`.
3. Until then: one `Cache` for all publish passes of a turn.

## Without touching the engine

- **Compact the journal.** The last record (`v1/compaction.json`, 9 days old) removed 0 segments; the oldest segment is 14.8 days old with 14 days retention. A smaller journal cuts the turn time in proportion. It changes the store and shortens the history that the replay checks read, so it needs the owner's decision. Not run.
- **Fewer publishers, fewer edits on slow ones.** A worker that publishes nothing runs in seconds. Prefer editing on the hub.
- Ignore rules help little: tickets are 7.5 % of the events, and `.git/objects` (42 %) is a shared realm by design.

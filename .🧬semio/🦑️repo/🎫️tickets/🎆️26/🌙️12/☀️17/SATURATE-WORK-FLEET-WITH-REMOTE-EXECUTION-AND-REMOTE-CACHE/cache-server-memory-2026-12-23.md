# Cache server memory, 2026-12-23 (pid 90101)

## Results

1. **No leak found. The growth is mostly resident memory that is not charged to the process.** At 20:00 the footprint was 2074 MB (149 MB compressed) and RSS 3.59 GB. Footprint samples: 2093 MB (19:53), 2187 MB (19:54), 2086 MB (19:56), 2074 MB (20:00), 1647 MB (20:24, RSS 2.40 GB), 1919 MB (20:44, RSS 2.27 GB). It goes down again, and so does RSS. Earlier samples of cache sidecars in this ticket (18 and 19 December, `🗑️generated/cache503`, `cache-fleet`) show 0.3 to 1.7 GB, peak 2.4 GB.
2. **The limit does not use RSS.** The governor judges `max(JSC heapSize, phys_footprint)` (`🌐️remote-cache/🧠️memory/🟦️.ts`, `remoteCacheMemoryMeasureV1`). Soft bound 3.84 GiB = 4.12 GB (`softPercentOfHost` 12, `🧠️memory/🧬️schema/🔣️.json`): collect and admit fewer sealed exchanges. Hard bound 6.4 GiB (20 %): drop caches. After 900 s above it, hand over to a fresh process (`🛰️sidecar/🗄️cache/🟦️.ts`, `recycleTimer`). At 2.1 GB footprint nothing is meant to act.
3. **RSS minus footprint (about 1.5 GB)** is pages that stay resident but are no longer charged: freed allocator pages (marked reusable) and clean file pages. This is an inference. `vmmap` would prove it, but it suspends the process, so it was not run. The server reads files and does not map them. A churn test reproduced the gap (below).
4. **The compression (`🗄️cas/🗜️packed`, landed 13:41) is not a leak in isolation.** 8192 pack and inflate cycles of 256 KiB, 128 at once, in a separate process: footprint 79, 87, 93, 95, 96, 105, 108, 109 MB (flattening); RSS 280 to 345 MB. It forced `Bun.gc(true)` per round, which the server does not. Per request it holds one zlib state plus, for values up to 256 KiB (16 MiB for tree reads), the whole value, briefly about three copies (`readCasPackedV1`). Both are bounded by the admission ceiling.
5. **One structure had no bound:** the tree digest memory. It is now bounded in a stage. It is small (45,057 rows, 12 MB file) and is **not** the reason for the gigabytes.

## Before and after 13:41

Source: `.cache/f/sidecars/build-cache.log` (starts 2026-12-22 15:58Z) and `v1/memory.json`.

- 22 December 15:58Z to 23 December 13:49Z: no soft bound message, over about ten processes. Pid 80958 ran 11 hours.
- 13:49Z, 13:53Z, 13:57Z (14:49 to 14:59 CET): pid 52480, started 13:46 CET, the first one after the landing, crossed 3.84 GiB three times and fell back to 3.2 GiB each time.
- No crossing since 13:58Z. The packed code changed again at 15:25 CET.

This fits an effect of the first compression version, but load differed too, and there is no continuous footprint series. It does not prove it.

## Structures that grow with requests

Live counts are from `v1/memory-facts.json` at 20:00. Paths are below `📚️library/🏗️build/`.

| Structure | Where | Bound |
| --- | --- | --- |
| Index rows (214k), columns, arena | `🌐️remote-cache/🗂️index/🟦️.ts`; `💾️store/🟦️.ts:131` | `entryCap` 922k from `indexBytes` = 21 % of soft; enforced at collection |
| Digest table (566k live, extent 822k), path table | `🗂️index/🟦️.ts` | freed by use count; arrays keep their high-water size, follows `entryCap` |
| Namespaces of the index | `🗂️index/🟦️.ts:323` | 65,536 |
| Provenance rows | `🧾️provenance/🟦️.ts` (`MAXIMUM`) | 500,000 |
| Consumption pairs, divergence rows | same | 1,024; 1,000 |
| Divergence evidence | `🧾️provenance/🗂️evidence/🟦️.ts:6` | 64 per class, 256 MiB |
| Nonces (92k at 20:00, 9k at 19:53) | `🛰️fleet/🪪️identity/🪟️nonce-window/🟦️.ts:18` | 1,200,000 and replay window |
| Sealed replay keys | `🔐️sealed/🟦️.ts` (`createSealedHandlerV1`) | 200,000 and 2x skew |
| Sealed bodies in flight | `🧠️memory/🟦️.ts` (buffer budget) | 2 % of host |
| Plain bodies in flight, action result 4 MiB, eager 256 KiB | `🖥️server/🟦️.ts`; `📂️entry/🟦️.ts:5` | admission ceiling times size |
| Admission queue, per-key writers | `🖥️server/🚦️admission/🟦️.ts`; `🖥️server/🟦️.ts` (`keyQueue`) | 300 % of ceiling; `keyQueue` |
| Claims, waiters | `🎟️claims/🧬️schema/🔣️.json:13` | 65,536; 4,096 |
| Claim cooling map | `🎟️claims/🟦️.ts` (`capped`) | time (cool-off), no count |
| Dropped keys | `💾️store/🟦️.ts` (`RemoteCacheDroppedKeysV1(20000)`) | 20,000 |
| Orphan follow list | `🧽️orphans/🧬️schema/🔣️.json:7` | 200,000 |
| Tombstones and causes | `💾️store/🟦️.ts` (`trimTombstones`) | `entryCap` |
| Superseded blobs | `💾️store/🟦️.ts` (`superseded`) | time (grace), dropped at pin pass |
| Pins, fresh, released, adopted, overlap | `💾️store/🟦️.ts` | pin ceiling = blob bound; cleared per pass |
| Ledger hours | `🧾️ledger/🟦️.ts:24` | 72 hours |
| Load profile samples | `🖥️server/📈️load-profile/🟦️.ts` | 60 s window, no count |
| Peer misses; relay `done` | `🧭️peers/🟦️.ts:142`, `:109` | 3 s life (pruned above 4,096); 4,096 |
| Lease state (15k digests, 42k settled) | `🗄️cas/📌️pins/🟦️.ts:176` | lease life, no count; dropped above hard bound |
| Held pins; touch map | `📌️pins/🟦️.ts` (`holdCasPinsV1`); `🗃️store/🟦️.ts:74` | 65,536; 4,096 |
| Held unit set | `🗄️cas/🫂️holders/🟦️.ts:126` | one snapshot per root, sized by the unit caches on disk |
| Inflight maps (publications, unpacking, mirror flights, digest jobs) | various | requests in flight |
| Tree digest memory | `🏷️retention/🍂️staleness/🟦️.ts:147` | **none** (now 131,072 in the stage) |

Heap detail: 6.9 M strings and 882 MB extra memory were counted at 19:46. JSC counts include garbage not yet swept. During a collection pass at 19:32 the heap fell from 864 MB to 281 MB, which suggests the live set is far below the peak. The pin pass alone creates hundreds of thousands of short-lived hex strings (`persistPins`, `writePins`).

## Fix (staged, not landed)

Stage: `~/.local/share/semio/cache-memory-bound-stage`

- The tree digest memory keeps at most 131,072 paths, least recently asked leave first, and a path whose file is gone leaves at once.
- The number is authored in `🍂️staleness/🧬️schema/🔣️.json` (new).
- Tests: shared vectors in `🧫️fixtures`, checked against `lru-cache` and a Python `OrderedDict` model.
- The Rust twin (`🦀️.rs`) still has no bound. Only tests construct it, and Rust builds were not allowed here.
- No user-facing text was added.

## Collisions

No stage under `~/.local/share/semio/` touches `🍂️staleness`. `cache-write-progress-stage`, `cache-scan-publish-stage` and several `cache-hits/*` stages hold `💾️store/🟦️.ts`; `held-puts-publication-stage` and `growth-sidecar-path-stage` hold `🛰️sidecar/🟦️.ts`. This stage holds neither.

## Open

- A footprint series: `memory-facts.json` is overwritten every minute, so no history exists. Appending one line a minute with the footprint would settle point 1 for the next case.
- If the footprint itself keeps rising toward 3.84 GiB, the governor acts there. Lowering `softPercentOfHost` would make it act earlier at the cost of more collections.

## Verification

- Red then green, 9 tests: with the live code the two bound tests fail (hashed 3 instead of 4; path `a` not cut); with the stage 9 pass, 0 fail, including the Python model and `lru-cache`. Run with `bun test` on a copy of the staged folder with imports pointed at the live tree, because `repo stage test` had not finished after 20 minutes on this host (load average 50). It was stopped.
- **Type check not run yet.** A landing (`cache-hits/stage-evening`, pid 5069) was still running at 20:56. When it ends: `bun "<ticket>/offload-saturation-quick-check.ts" ~/.local/share/semio/cache-memory-bound-stage` until 0 errors.
- The stage is not to be landed before that check.
- Hub rule slip: my `repo stage test` (about 19:58 to 20:19), the two `bun test` runs and the churn test overlapped that landing. I had gone by `repo land status`, which showed no lock.

# Audit A22: Re-measure of the Shared Compiled-Unit Store and Fleet Cache (W30)

Read-only audit by lane A22 (wave 1127). Measured on 11/29 at about 16:00-16:10 CET with product read-only commands: `repo cache status --json`, `repo fleet status --json` (summary and `--origin=<id> --json` per origin), `repo remote-cache status`, and file reads under `S/` and the cache-server directory. No build, no git write, no process killed. Raw captures are in the lane scratchpad (`/private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/a22/`).

Caveat: the `S/origins/*/metrics/t*.ring` files are binary (`SMRG` header) and no reader was found, so per-origin figures come from `repo fleet status --origin=<id> --json` (`sections.rates`, windows 900 s / 3600 s / 86400 s), not from decoding the rings directly. `cache status` reports `unit-cache` size as unmeasured (`source: unknown`); the unit store is therefore measured through the cache-server directory and `S/`.

## 1. Store size and entries

| Item | 11/29 16:0x (now) | Reference point |
|---|---|---|
| Fleet cache-server AC namespace (`.cache/b/p/m/fleet/cache-server/v1/main/ac`) | 202,108 files, 909.6 MB on disk | `remote-cache status`: 202,396 entries, 275 MB |
| Server blobs (`remote-cache status` `blobs`) | 71.7 GB referenced, 75.7 GB bound, 7.57 GB reserved, 0 evicted | 48 h retention target |
| Retention (`remote-cache status` `retained`) | 12.05 GB written per hour, funded 6 h of 48 h target (`fundedBelowMinimum: true`), 1,243 dangling drops | 11/28 17:22 compaction: 640,143 snapshot entries, 244,678 blobs removed (43.9 GB) |
| `S/blobs` | 35.9 GB (du) | not measured earlier |
| `S/fleet` | 17.6 GB | |
| `S/bootstrap` | 14.9 GB | |
| `S/snapshots` | 3.3 GB | |
| Cache-server counters (cumulative) | AC hits 2.87 M / misses 5.90 M / stale 0.87 M; CAS hits 21.6 M / misses 8.0 M / rejected puts 1.57 M; 139 restarts | `counters.json` |

The unit store is roughly 2.8 GB on disk for the server directory, and about 72 GB of blobs referenced. Retention is the binding constraint: the store keeps about 6 hours, not the 48 hours it targets.

## 2. Hit / miss per window (fleet-wide, from `repo fleet status --json`)

| Counter | 15 min (16:00) | 1 h | 24 h |
|---|---|---|---|
| Local cache hit / miss | 45,313 / 8,812 (84 % hit) | 196,666 / 69,623 (74 %) | 6,636,146 / 2,025,942 (77 %) |
| Remote CAS hit / miss | 40,684 / 8,236 (83 %) | 160,838 / 46,839 (78 %) | 5,798,005 / 1,785,428 (77 %) |
| Remote AC hit / miss | 10,902 / 8,501 (56 %) | 50,499 / 45,012 (53 %) | 963,882 / 1,347,819 (42 %) |
| Units compiled | 1,622 | 9,952 | 243,895 |
| Units restored local / fleet | 166 / 1,239 | 2,278 / 4,538 | 33,682 / 22,477 |
| Units restored (share of all units) | 46 % (1,405 of 3,027) | 41 % (6,816 of 16,768) | 19 % (56,159 of 300,054) |
| Offload out | not in fleet window (origin sum: 0) | 47 (origin sum) | 2,188 |

Remote-hit vs local-hit among restored units: 1 h 4,538 remote vs 2,278 local (67 % remote); 24 h 22,477 remote vs 33,682 local (40 % remote).

Per origin, 24 h (units restored / compiled; CAS hit / miss; AC hit / miss):

| Origin | Compiled 24 h | Restored 24 h (local + fleet) | CAS hit / miss 24 h | AC hit / miss 24 h |
|---|---|---|---|---|
| g1-m01 | 17,280 | 3,498 | 203,052 / 124,616 | 63,188 / 71,291 |
| g1-m02 | 11,496 | 142 | 298,823 / 112,858 | 75,465 / 68,259 |
| g1-m03 | 1,464 | 1 | 104,788 / 25,781 | 33,018 / 21,985 |
| g1-m04 | 0 | 0 | 29,475 / 4,882 | 19,512 / 6,472 |
| g1-m05 | 0 | 0 | 4,700 / 844 | 3,223 / 3,874 |
| g1-m06 | 6,266 | 1,426 | 168,804 / 57,609 | 89,405 / 45,446 |
| g1-m07 | 7,909 | 3,345 | 216,096 / 64,833 | 68,911 / 55,146 |
| g1-m08 | 29,421 | 9,857 | 183,581 / 124,007 | 60,383 / 109,736 |
| g1-m10 | 64,619 | 14,864 | 432,422 / 320,226 | 111,260 / 217,610 |
| g1-m11 | 36,864 | 5,722 | 376,940 / 192,742 | 123,893 / 123,224 |
| g1-m12 | 10,441 | 2,152 | 163,472 / 69,023 | 64,449 / 51,529 |
| g1-m13 | 2,420 | 44 | 96,746 / 20,338 | 41,320 / 18,277 |
| g1-m14 | 29,426 | 11,017 | 203,992 / 169,052 | 85,279 / 116,308 |
| g1-m15 | 18,184 | 204 | 490,425 / 178,884 | 74,569 / 79,264 |
| g1-m16 | 1,366 | 606 | 32,505 / 12,412 | 12,092 / 5,495 |
| g1-server | 6,843 | 3,393 | 2,792,184 / 307,321 | 37,915 / 353,903 |

Workers m01, m03, m04, m05, m13 and m15 restored almost nothing from the fleet in 24 h, so their restores were mostly misses. g1-server holds the bulk of the local hits (6.6 M), not a worker.

## 3. Comparison with the earlier numbers

| Point | Hit/miss reported then | Now | Verdict |
|---|---|---|---|
| 11/27 00:00 (brief) | m01 counters hit 82.8k / miss 270k (23 % hit); skip 77k | m01 24 h: units restored 3,498 vs 17,280 compiled; CAS 62 % hit | Improved for m01 CAS, but unit reuse is still low |
| 11/27 06:25 (A5, handover 07:06) | unit-cache hits 233k / misses 31k per 15 min (88 %); offload out 494 / 15 min | 15 min: local 45k / 8.8k (84 %); offload out 47 in last 1 h | Hit ratio holds; volume fell about 5x; offload collapsed |
| Handover 07:06 "remote-hit sha-identical" | H40 sha proof | not re-measured in this lane | Not verified here |
| Brief "nothing computed twice" | goal | see section 4 | Not fully met |

Handover claim "cache hits dominant" still holds at the cache-counter level (77 % local hit over 24 h). It does not hold at the unit level: only 19 % of units are restored over 24 h and 41 % over 1 h. Most work is still compiled, because 9 of 16 workers are ready and 6 working, while the rest refuse for no headroom (fleet summary, `attention`).

## 4. Duplicate computation evidence

- Fleet keys section: `origins 2, units 0, differing 0, dependent 0`. No unit key has been found with differing output across machines in this snapshot.
- Claim log (`cache-server/v1/claims.jsonl`, 16:03-16:05 window only, 2 min, 337 lines): 264 claim events over 134 distinct AC addresses. 56 addresses were claimed more than once, all by the same owner (renewals with a 30 s TTL). One address (`ac/d607fa94…`) was claimed by g1-m11 and then by g1-m14 within 25 s, which is a concurrent duplicate computation of one key. This is one event in a two-minute sample, so the rate is not established.
- Divergence skips (`cache.skip.diverged`): 48 in 24 h (m02 13, m12 5, m01 1, others 0), 5 in 1 h. These are same-key, different-output signals (nondeterminism), not proof of duplicate work.

## 5. Top 3 causes of misses (24 h, `cache.skip.*` total 10,211; 1 h total 515)

| Rank | Reason | 24 h | 1 h | Evidence |
|---|---|---|---|---|
| 1 | `upload-entry-gone` (the server no longer holds the entry the worker tried to upload) | 8,346 | 0 | Worst: m10 2,897, m11 2,520, m14 1,350, m08 797. `remote-cache status` retention: 6 h funded, `dangling` drops 1,243, bound 75.7 GB, 12.05 GB written per hour. The store is evicting before a worker's upload lands. |
| 2 | `key-incomplete` (the key does not cover every input) | 596 | 472 | 472 of 472 in the last hour are on g1-m08 (24 h: 591 on m08). A key-contract gap on one machine, appearing now. |
| 3 | `path-dependent` (output depends on the absolute path) | 521 | 15 | Spread over m10 71, m14 68, m11 26, m15 96 (24 h). Matches offload reason `path-dependent-output` (27). |

Also: `other` (700 in 24 h, unclassified) and `diverged` (48, see section 4) are larger or equally relevant but not classified. Offload declines are a separate cause of lost remote work: `local-slot` 154,806 and `cheap` 77,130 in 24 h, `not-portable` 3,187.

## 6. Blocker status

- W30 (re-measure after refill): measured here. The refill has not restored the hit picture the handover described: unit reuse is 19 % over 24 h, the store retains only about 6 hours, and offload nearly stopped in the last hour.
- Not in scope and not changed: no build, no product state, no git write, no process touched.

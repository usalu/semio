# Native JSON member index

The JSON grammar cursor uses a compressed binary index for object keys. Its leaves point to the existing entries, so the parser keeps the source order and preserves the original member slot on replacement. Each decoded UTF-8 byte has a leading presence bit. This distinguishes the end of a key from an embedded zero byte and gives escaped and literal spellings of the same key the same lookup. A search follows increasing bit positions and compares the candidate leaf byte by byte. Inserting a distinct key adds one branch through the framework’s original paged-candidate effect. Unfinished parsers return that backing through the same controlled retirement as their other resident fields.

The old linear suffix exhausted a 200,000-unit Work grant for 1,024 reverse-ordered keys sharing a long prefix. The indexed cursor completes the same case under the same grant and reproduces all original bytes. The neutral corpus also compares with Serde JSON on replaced values, original key order, empty keys, embedded NUL, Unicode and escaped-equal duplicates. The original effect tests refuse a branch reservation one byte below the quoted grant, cancel with the page reserved or the link published, and return exactly the admitted backing on controlled close. All ten pack-json library tests passed.

On the immutable debug frontend `191dd29d39`, the graph worker completed the unsorted numeric-order fixture in median 33.31 ms at 32 rows, 204.99 ms at 1,024 and 804.75 ms at 4,096. The public private-checkout inputs fixture passed 126 assertions. The previous installed optimized frontend reached a 30-second cutoff on the 4,096-row case. The finite-work and cancellation changes published alongside the index were also active in the debug worker.

With the same keys sorted and project order carried explicitly, nine interleaved debug trials measured medians of 30.38 → 34.58 ms at 32, 167.52 → 202.36 ms at 1,024 and 641.09 → 761.88 ms at 4,096. The earlier cursor checked an ordered append against the last key. The indexed cursor additionally visits, publishes and retires a branch for each distinct key. The result bytes matched throughout.

The locked MSVC and Linux ARM64 release source audits passed all 364 authored-unit checks. The parser library used 17 files, 258,949 bytes and 3,273 active lines on either target. Its index leaf used one source file, 12,502 bytes and 249 active lines.

## Ordered keys and short probes

The follow-up compares each ordered key against the last member and only builds the index when a key sorts before that member. It indexes the previous entries from their admitted pages under independent resumable turns. A branch also remembers one existing member. If its distinguishing bit falls beyond the incoming key's end marker, the lookup goes directly to that member and obtains the first differing bit before proceeding. This prevents a short absent key from traversing an arbitrarily deep branch chain established by longer keys.

The focused Rust suite passed 11 tests. Ordered input allocated zero index backing. In the 96-row length-skew fixture, the short absent key finished within its 16-turn lookup budget. The full companion suite passed 71 tests. The targeted MSVC and Linux ARM64 source audits measured 17 files, 259,043 bytes and 3,274 active lines for the parser and one source file, 15,678 bytes and 315 active lines for the index.

The immutable debug frontend with SHA-256 `567e934a9ce5b0a9986de361415a57cccde97134f2de92dedee484fe4f2aaa02` passed all 126 assertions through ordinary native and retained Go public inputs against the same issued graph. The public fixture ran in 14.52 s including retirement.

Seven interleaved pairs through the actual graph worker matched outputs for both key orders. The before frontend used eager indexing. CPU is the sum of child user and kernel time.

| Key order | Rows | Median child CPU, before → after | Median elapsed, before → after |
| --- | ---: | ---: | ---: |
| Ordered | 32 | 51.219 → 52.104 ms | 103.99 → 109.24 ms |
| Ordered | 1,024 | 219.730 → 193.926 ms | 223.90 → 197.70 ms |
| Ordered | 4,096 | 876.257 → 728.673 ms | 960.97 → 755.05 ms |
| Numeric suffixes | 32 | 37.337 → 35.308 ms | 38.96 → 37.30 ms |
| Numeric suffixes | 1,024 | 233.642 → 211.216 ms | 239.51 → 218.02 ms |
| Numeric suffixes | 4,096 | 922.807 → 855.507 ms | 1,076.26 → 1,042.48 ms |

At 4,096 ordered rows, child CPU ranged from 808.757 to 1,303.066 ms before and from 678.419 to 827.285 ms after. A separate nine-pair batch during concurrent host compilation measured a wall median of 2,351.13 → 2,422.33 ms at that size. The earlier isolated index-only model measured a trade-off when the first descending row followed an otherwise ordered list. At 4,096 rows its median was 109.689 → 141.317 ms, reflecting one replay of the preceding entries.

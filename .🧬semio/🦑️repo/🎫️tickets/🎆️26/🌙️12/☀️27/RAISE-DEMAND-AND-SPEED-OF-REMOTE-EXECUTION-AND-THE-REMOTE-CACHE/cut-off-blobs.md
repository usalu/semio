# Cut-off blobs in the hub's store (one run, 29 December, about 03:50 to 04:02)

Script: `cut-off-blobs.py` beside this file (read only).
Run: `python3 -I cut-off-blobs.py ~/.cache/semio/cas <repo>/.cache/b/p/m/fleet/cache-server/v1/main`

## Result (measured): no cut-off blob found

| What | Number |
|---|---|
| index shards walked | 214 of 259 (stopped at the 12 min limit) |
| entries read / unreadable | 112,835 / 3 |
| output trees read | 359 |
| distinct blobs named by an entry | 56,047 |
| of these compared with `stat` (raw) | 52,001 |
| of these absent from the store (not judged) | 4,046 |
| size differs | 10, all hashed: content sound |
| random sample below 1 MB, hashed | 300 of 300 sound |
| objects in the census | 98,719 (47.3 GB) |
| census objects not compared | about 46,700 (the sample judged at most 300 of them) |

The 10 differences name size 1 for blobs of 1.3 to 4.2 KB. All come from two snapshot records of closure leaves.
`🪪️graph-state/📦️project-records/🍃️leaves/🟦️.ts` writes `size:1` for a leaf of unknown size (read).

## Limits
- About 47 % of the census objects were not compared: no walked entry names them.
- Packed blobs: none among the named or sampled ones. The script compares only their header, which a cut-off input would not betray; only unpacking does (inferred).
- `size_bytes` comes from the client that wrote the entry, so it is independent of the stored file.
- Census and store moved during the run, so the difference to the census is approximate.

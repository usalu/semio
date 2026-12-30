# Live follower debt and peer changes

The local daemon's `replica-cut.json` was 1,315 ms old during the [bounded read](live-cut-gap.py). The cursor positions, published head sample and deliberate sync-off agreed across the sample. Ten peer cursor positions matched, 11 were behind, and g1-m09 had a zero cursor without a published head. The sampled g1-server cursor was at segment 1495 byte 1,004,875 and its published head was at segment 1519 byte 1,147,324. The worker's own cursor and published head matched at segment 110 byte 119,298, with the same pinned journal head digest. Python captured 23 origins including g1-m12, and independent Node arithmetic checked all 23 classifications. Runs `20261227T065740150Z-41340-4qh03p` and `20261227T065804363Z-44638-z0b17b`.

All 36 segment paths across the 11 behind peers were present at observation. The named tail intervals covered 31,525,140 bytes with the checked endpoint positions on newline boundaries. Of these, 25 files and 29,125,952 bytes belonged to g1-server. This was a file presence, size and endpoint diagnostic. Run `20261227T065821946Z-47096-f889ui`.

A separate bounded raw-event read scanned 31,530,401 bytes and 104,220 journal records over the same 36 segments, matching 98 puts by seven peers on 13 of the 65 unpublished-ledger paths. At least one sampled head advanced during this longer scan, so the resulting windows are not a common fleet cut. Independent re-reads verified each of the 98 source lines by origin, segment, byte offset and SHA-256. None of their output digests matched any held version recorded for those paths. Neither of the two historical custody gaps was recovered. Runs `20261227T065853915Z-51443-g4dwzy`, `20261227T065927020Z-55935-vagpua` and `20261227T065959474Z-60286-h0b2xm`. These counts establish raw peer activity overlapping local edit paths, not causal acceptance or scope-complete winners.

## Coupled fixture changes

Two g1-m10 events name exact held local bases under `📸️cut/🌱️bootstrap/🧪️tests`. Independent current-file hashes still matched both bases. The referenced shared blobs had the exact expected lengths and SHA-256 values.

| File | Segment and byte | Local base SHA-256 | Peer content SHA-256 |
| --- | --- | --- | --- |
| `dispatch-schema.json` | 31, 948009 | `c21b09dec91f6f321d67c414c988fbeb32cf9e80a9c3cb96a08dd0d0266ed500` | `88c0eeb1310c6711706f51f68b8ee30b5a215214cc435a15620da7dec71ea51a` |
| `dispatch.json` | 31, 948445 | `3700c45c70d7929babe88ecab12b4b3e277d5bcaf58d26b405065cecca3c37b6` | `bef4ae1290d3bccf4a7b0313dc36d8bca14fb17f45167789390ea47cdddf8d5c` |

Ajv validated the paired local schema and six-row fixture, and paired peer schema and nine-row fixture. The local schema rejected the peer fixture's additional properties, and the peer schema rejected the local fixture's missing required properties. Each transition can match its own file base while a mixed checkout fails. The raw events do not carry a change-set binding. Keep them coupled during any recovery review, and defer source activation until an accepted cut accounts for the complete pair. Runs `20261227T070058619Z-68691-j5n1ee`, `20261227T070123028Z-72194-ursj7f`, and `20261227T070136359Z-74053-tivhms`. No local file or peer event was applied.

Direct status reads still showed `gate.parked:true`, `store:ok`, `attesterReady:true`, and `publishGround:unsealed` for g1-m12. Neither g1-m09 nor g1-w1 had a readable head, attestation, retirement, sidecar or home file at the queried paths. That scoped absence is insufficient to remove them from an independently required roster. Run `20261227T065907237Z-53234-7udakq`.

The current TypeScript publisher's actual `markSetsV1` emitted a single two-member set when given both exact peer events in one quiet window. It emitted no set for separate singleton windows, which matches the absent marks on the actual journal records. Run `20261227T070659384Z-19797-ampf99`. This demonstrates the grouping boundary in the current implementation without establishing the historical publisher's flush timing. The [pair batch diagnostic](peer-pair-batch.md) found the exact two local preimages but withheld a proposal because there was no common accepted cut. Neither current code nor this diagnostic upgrades the raw journal records to an authorized atomic batch.

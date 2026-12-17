# Hub reopen patch replica parity

Read-only worktree and Store comparison through the captured heads at 2026-12-12 08:31:18 UTC. No source was changed or published. The two exact patch targets are recorded in `🗑️generated/hub-reopen/base.json` and `test-base.json`.

| Target | Patch base SHA-256 | Current local SHA-256 | Folded Store SHA-256 | Bytes |
| --- | --- | --- | --- | ---: |
| `🎯️targets/🧊️wgpu/🚚️browser-frame-transport/🟦️.ts` | `424a9e0436a194a88decdd9c283666f60891d51cb735164eef6e2b817785d891` | same | same | 49,953 |
| `🧪️tests/📨️browser-frame-transport/🧱️generations-faults-and-hooks/🟦️.ts` | `7b83309444a09afdf1a91d4ff967ce03943ac0de20d88fc113b7b2c5fd41f50e` | same | same | 9,183 |

Both local digests were read again after the Store scan and remained equal. The Store baseline is the complete `snapshots/g1-m06/1797046781608-000000-g1-server.json` manifest with per-origin cursors. Both exact entries were `put` by g1-server with the listed hashes (HLCs `1796958689664-000230-g1-server` and `1796958677882-000060-g1-server`). The corresponding `v1/blobs/<first-two>/<sha256>` bytes were individually read and verified against both manifest SHA-256 and length. They equal the local bytes, so no differing peer blob exists in this observed cut and no extra peer file was written.

For every origin whose published head advanced beyond that snapshot’s cursor, bounded complete journal bytes were scanned for the two exact UTF-8 paths: g1-server segment 1461 `[1240625,1367259)`, 1462 `[0,1100990)`, 1463 `[0,1317710)`; g1-m11 segment 205 `[470347,518201)`; g1-m13 segment 26 `[957575,1134692)` and 27 `[0,577383)`. No matching events occurred. All ranges ended on newlines and every line parsed as JSON. The latest g1-server head was `g1-server_1463_1317710_3985_1797064067275-000000-g1-server`; g1-m11 and g1-m13 heads were respectively `g1-m11_205_518201_2062_1797050359647-000190-g1-m11` and `g1-m13_27_577383_1583_1797048904453-000000-g1-m13`. Those three head names and both local hashes were rechecked unchanged at 08:31:18. This is a point-in-time fold over the published heads, not a guarantee against later peer writes or an authorization to overwrite a subsequently changed preimage.

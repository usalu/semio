# Archived historical generated BIM logs

These inactive top-level generated logs were at least 48 hours old, unreferenced in the current ticket outside generated output, and had no open handle at the eligibility and replacement checks. Each gzip archive restores byte-for-byte to the recorded SHA-256 and passed the system gzip integrity check.

| Original basename | Original bytes | Archive bytes | Original SHA-256 |
|---|---:|---:|---|
| bim-light-run2.log | 4302978 | 251691 | 3d6ef302e7e0ef706a619b5e61c22bf01a4627a82db9292ca6e3f5613780ff38 |
| dec6-derive-check.log | 5077557 | 387005 | ee48c12189811575daf03768d4d8d371412269a344d9186e4151a1985f2a8275 |
| dec6-react-activate.log | 15422138 | 900870 | 6f413e50f8ec9e21b2ae6f61d2dd5c6cd1bbc52822d9784c7832caf8cb90dcfc |
| gest-run13.log | 8619288 | 654547 | c3de55e27781f1a2fcb5a509ad8a0b2d86d19f54f142a3ed9bf77b53e681741f |
| gest-run14.log | 6907291 | 606786 | 78e0abbe2dd5acbf241e176bfcbd17496ba93b676cb29756d49adb21a610b5cb |
| gest-run7.log | 5017292 | 361917 | 921e0813890123e1cf8de81a86af0b4ce0c959b610bc6164c4037056288a7342 |
| gest-run8.log | 9785509 | 899850 | 45e16f39fa6f5b18671f2884a9a939722ea9104b00da94a2fcb4f9a87d045250 |
| infra-meta10.log | 6735501 | 403222 | ff798c66025282e1b85444f55deab671a219cfca613ade1238ae5ca8a91c8981 |
| rust-sealed-tests.log | 22293820 | 1895302 | cd3fdf426a08ea343159a1939fa622d2a94a25603984d4aded0fd9eab1da02bf |
| snapshot-typecheck-3.log | 14338778 | 1020072 | 608d524688a93d0118ee847cfe885198ffd94855158f7c8cc20d584c8fb7229f |

Physical filesystem samples during the operation were 21,573,087,232 and 21,664,018,432 available bytes. Other owners and the Warden were active, so this sample difference is not exclusively attributable to archive creation. The net logical reduction was 91,118,890 bytes.

At 07:23:04 UTC the authoritative disk state still classified the volume as hard. Actual physical free space was 21,628,518,400 bytes. The base hard watermark plus lookahead was 19,977,757,696 bytes, and the existing hysteresis adds 4,831,838,208 bytes while recovering from hard. The resulting exit boundary was 24,809,595,904 bytes, leaving a 3,181,077,504-byte deficit at this sample. See managed read `20261210T072304618Z-36864-rhels5` and the existing Typescript `diskWatermarkLevelV1` implementation. Recovering a small amount of space did not clear the policy's hard state.

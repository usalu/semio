# XLSX current source recovery

## Active test-owner follow-up

At about 13:49 UTC `20261227T134911365Z-44033-w0ix1v` found a third digest for the missing test-only `worksheet-slot.rs`, on g1-m11 alone. Five other peers still lacked the file. A contextual read `20261227T134957327Z-55889-5dv32d` found that g1-m11's test entry and production worksheet-name entry differ from the live copies, while the separate `slot.rs` implementation agrees across sources. The missing test was left to the live author and replica synchronization. The production WASI source preflight does not include that test owner.

Restored exact authored bytes to previously absent live paths using exclusive links and matching authenticated peer SHA-256 receipts. The sealed snapshot was not edited. Paths below are relative to the XLSX base.

| Path | SHA-256 | Corroborating peers |
| --- | --- | --- |
| ✏️editor/📚️worksheet-name/🦀️.rs | 7b94ccea816beaa3d3f63b669d849cd2ce0ce434f04d669c9f057f9752edf78b | g1-m14, g1-m16 |
| ✏️editor/📋️clipboard/tab-separated.rs | 979f1fff7d052fa8b74c2ee65acc3366baab01643e9dc669f7af59361ceb043c | g1-m14, g1-m16, g1-m22 |
| ✏️editor/📋️clipboard/native-packet.rs | 278b195dba8b4692406c3778e473d7158a32364c39b7bd30b55dec1aa0a446f6 | g1-m14, g1-m16, g1-m22 |
| ✏️editor/📋️clipboard/packet-writer.rs | 2beb96bd421380a20d12f358a41e5ac09a962f6c6778453a17d99b0acb56c0ba | g1-m14, g1-m16, g1-m22 |
| 👁️viewer/🎭️modes/👁️view/🪟️windows/🪟️main/picture-raster.rs | a22936ab27fa7f8768265fc6382795355fa8fb8e1f370e2f9f39fdcf73410636 | g1-m14, g1-m16 |
| 🧬️schema/💡️inferences/📘️workbook/bands.rs | 741391ab99b0a593e8f82b8d58246dd001fb6c31a7ef3b8a69757d5c18a9bd00 | g1-m14, g1-m16, g1-m22 |
| 🧬️schema/💡️inferences/📘️workbook/worksheet-names.rs | 269a113ef71a2ab79dea72d968f0579d21e1af2d366b555ee981f605b77b9ba4 | g1-m14, g1-m16, g1-m22 |
| 🧬️schema/🔺️diff/🪡️worksheet-cells/pane.rs | 0cf3c075a4b7f124c6c9bb281459bab8712f355f3ad419a74ca2f219a58c217b | g1-m14, g1-m16, g1-m22 |
| 🧬️schema/🗣️vocabulary/sheet-id.rs | 11266292366319091f63e1ae58f789c3635736e1b18522e4c15db046cb513550 | g1-m14, g1-m16 |
| 🧬️schema/🔺️diff/🪡️worksheet-cells/pane-test.rs | b62cba172e5e8e62bd524b51ac9928744673703c97c1386e94466ece9cc8d827 | g1-m11, g1-m20 |
| ✏️editor/📚️worksheet-name/blank-payload.rs | fa8e497a57e6dd5496f4a028b1e96d92feeb99703ef405bf2c40dd82ebaba6da | g1-m14, g1-m16 |
| ✏️editor/📚️worksheet-name/blank-document.rs | 6e3e99b3e7e48ea0e2deefcc46debad193fc2b7b12a0bbd306c7ee5f28b44be3 | g1-m14, g1-m16 |
| ✏️editor/📚️worksheet-name/part-fields.rs | 1ac8217b14e4afade234a69af1df1465d371371a757a08462116996862876017 | g1-m14, g1-m16 |
| ✏️editor/📚️worksheet-name/sheet-entry.rs | 282cfbc921652bf79c84485e52698c8a28e180539e22894e2f26535828da1045 | g1-m14, g1-m16 |
| ✏️editor/📚️worksheet-name/collector.rs | a7be403b1b6af2dacaf8821abec3ca830a815dbd892026e33bddd28f66670527 | g1-m14, g1-m16 |
| ✏️editor/📚️worksheet-name/slot.rs | e1bdbdc87a9555851d0e3006655bdc50fde05cc1f73f94ff030265f51f9da634 | g1-m14, g1-m16 |

Live preflight run `20261227T132718272Z-25684-2t64gj`: 1137/1137 units completed, zero errors, two generated references skipped. This preflight does not establish test-only closure.

The original `✏️editor/🧪️tests/🔌️mounted-store/worksheet-slot.rs` remains absent. Only g1-m11 supplied it (15404 bytes, SHA-256 `a6947979e88afbd7f83070457044dd2211549bba3c1b47d3fd27bad241d351ae`); no second authenticated copy or matching conflict record was found. Other available queried peers reported missing; g1-m03 refused, g1-m04 and g1-m13 were unreachable, and g1-m09 is not enrolled. It was not restored.

Evidence: managed mesh runs `20261227T132526177Z-20061-rw01va`, `20261227T132631947Z-23049-ylgq27`, `20261227T132648831Z-24024-hus8qy`, `20261227T132735069Z-26341-2s31mn`; conflict lookup `20261227T132813267Z-28060-dypdii`.

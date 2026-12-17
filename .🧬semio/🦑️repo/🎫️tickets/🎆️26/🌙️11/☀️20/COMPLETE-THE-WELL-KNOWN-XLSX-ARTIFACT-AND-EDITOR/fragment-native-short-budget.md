# Native fragment short-budget smoke

The isolated fe948b candidate and exact preserved preimages are in `🗑️generated/fragment-native-smoke/inputs.json`. It applies the split fragment scanner, changes only ActionPacket's scan minimum to `minimum_scan_work()`, and adds a smoke using the staged TSV with repeated fragment fields. It asserts no Work-2 progress, forward scan at Work 3 and 8, first matching ordinal 2, and paid close of the source. It retains the earlier route episode and Work-test changes in that overlay. The TSV and all edited overlay sources were verified against their recorded preimages immediately before application.

The focused locked `semio-s-artifact-stdio-xlsx-base-native-packet` test `fragment_scan_advances_with_short_original_work` was submitted through repo Cargo as PID 28617, capture `🗑️generated/fragment-native-smoke/capture.json`. Verdict pending; this is a fragment scanner test, not a complete mounted packet-route Work-8 proof. The live tree and bcf783 were not edited.

Repo admission status while queued: requested 1,658 MB; available headroom was 818 MB. No compiler verdict was present at that point.

The scheduler admitted the run after its memory wait, but the repo/cargo MCP call timed out after 300 seconds before a test verdict. PID 28617 exited and the capture has `receipt: null`. This is not a pass or compiler failure; the exact candidate remains staged for a retry.

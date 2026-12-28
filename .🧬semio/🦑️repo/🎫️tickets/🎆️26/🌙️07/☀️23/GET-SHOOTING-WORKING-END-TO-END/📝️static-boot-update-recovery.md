# Static-site boot updater recovery

The live static-site install entry imports `../🛡️update/🟦️.ts` and calls `installHeldUpdateNoticeV1`; the target was absent. The authenticated `g1-m10` entry has the same SHA-256 as live (`9093753ae5dfd7a1e61e6875b3df774b40ae1cd7c74619f82a229d4720e1c0a1`). The complete updater subtree was present and identical on `g1-m10` and `g1-m22` (`20261227T093752106Z-67446-091804`, `20261227T093757248Z-67618-g1qy4v`). Its four files were exclusively created and verified without overwriting existing files (`20261227T093812674Z-68361-wbcrm0`):

| File in `🚀️boot/🛡️update` | SHA-256 |
|---|---|
| `🟦️.ts` | `8f6cc63bd816bed3a089dda4dd72d94f4a49d065b283bb54e5b26adb1f3f82da` |
| `🔣️.json` | `32a57906a8a7c29e7efa879cd8d233662f0546d1f9078e1e134ddc5f841c2e00` |
| `🧪️tests/🔣️.json` | `54390b3e93c499c19387011abc89b29c9a922dc42235f93b8ceb34712d093388` |
| `🧪️tests/🟦️.test.ts` | `ed848e406eac47c3ff01f5d232fef42384d0e252a1db17f15da237eb44f6c75d` |

The restored neutral-corpus and jsdom/Ajv tests passed 9 tests and 83 assertions (`20261227T093831166Z-69302-22n0nn`); existing static boot tests passed 16 tests and 59 assertions (`20261227T093900384Z-70342-b2ru04`). The actual install entry and its relative imports bundled in memory for the browser (`20261227T093840290Z-69657-3ab48s`). This is not a Pages publication or browser acceptance run.

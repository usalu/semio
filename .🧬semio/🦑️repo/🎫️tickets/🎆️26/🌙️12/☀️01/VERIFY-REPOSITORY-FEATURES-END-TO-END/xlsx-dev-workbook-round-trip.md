# XLSX Dev Workbook Round Trip

The dev editor remains at http://127.0.0.1:6073/. Chromium completed the Transitional pooled workbook journey. It opened the input through the file picker, changed A1 from `ID` to `  XLSX round trip  `, downloaded the workbook, changed the live cell to an unsaved sentinel, reopened the download and observed the saved value. The harness independently streamed the Office core URL observed by Chromium and recorded SHA-256 `b7f82b15ca1a496140476b62c1207ca53fea49f4613a72ab55ff271905d5a338`.

Python ZIP and XML parsing independently confirmed the exact A1 text, five unchanged logical cells, both worksheet names, and the checked Transitional relationships. The save digest was `19979ffe4f99f72e01cfa89131d9b1efa0f5105808d5430f16c66a2e3d718484`.

## Startup corrections

The first dev launch was suspended before it had a memory reservation. Its command line mentioned the future Vite script, which the Warden attributed to the parent process. The managed script launch started the actual Vite child only after admission. The Warden classify-by-program fix is covered separately.

The second startup reached Chromium, which returned `natural-file.invalid-request` when retaining the first opened workbook. The catalog limit includes the generated document directory and the longest genesis stage filename. The ticket-local absolute path yielded 271 UTF-16 code units, above the 256 limit. A shorter cache alias resolved to the same ticket data and brought the maximum to 182. The same browser replay succeeded after restart.

## Source and native verification

Publication metadata associated the served core with source tree `034239a3d947efd1fea85c35e6b32b8dadd9a1626f3c80a198f7842c2e29733e`. The current-source acceptance check returned a mismatch. This dev replay establishes behavior for that published core. A fresh Office build and both profile gates are still required.

Two isolated native scheduler journals recorded real heartbeat expiry before the command trees were terminated. The reactor last heartbeat was at 1796328959166 ms and the loss at 1796329057694 ms. Its retained Warden receipt accounts for 1283 ms, leaving 97245 ms against a 90000 ms limit, so that receipt alone cannot explain the missed heartbeat. The natural-file fixture last heartbeat was at 1796329231325 ms and the loss at 1796329415256 ms. The Warden receipt accounts for 162700 ms after the last heartbeat, leaving 21231 ms. Its pinned source snapshot validates the old closed receipt shape, which rejects the history field produced by the live Warden. The fresh native retry must capture a reader that understands the current receipt. The reactor case also needs a fresh result and an explanation if it recurs.

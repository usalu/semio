# Reconnect during IFC editor startup

The chooser retains the selected language and automatically resumes the editor import after the browser reconnects. A failed import while offline shows a localized waiting message. A reconnection during an outstanding request is recorded, so the failed request can trigger a single fresh attempt afterward. Ordinary request failures retain the existing explicit Retry control. The editor and edition worker still load on demand.

On exact R310 bytes Chromium reproduced both startup failures. A German-language startup after network loss offered no waiting state or automatic recovery, and a pending import that failed immediately after connection recovery stayed on the chooser. A transient failure in the shared JavaScript module already retried correctly. [Startup browser tests](ifc-startup-recovery-browser.test.ts)

The virtual fix passed five Chromium cases and 55 assertions in `20261230T042329424Z-60542-9qgbqo`, including both red scenarios, existing manual Retry, shared-module retry and exact split IFC4.3 import and export. The preceding red is `20261230T042314972Z-59671-8a5u68`. Stock Firefox 162.0.1 passed startup, authored opening edit, native IFC download and PNG export on the same candidate `20261230T042804217Z-75330-5owvmm`. Strict TypeScript passed in `20261230T042314964Z-59669-a3w65k`.

Two builds authenticated to `8e8d4b4d9aa2f264c23ec4cd437cc0fc88beb6fae65bbe97bb041529de24f151` in `20261230T042352693Z-62657-z0zx5m`. Only the loader and its cache version in index.html changed. The loader grew from 1,252 to 1,565 bytes (`20261230T042618571Z-69781-x5jyrf`). This candidate is separate from the staged R309 checkout.

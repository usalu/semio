# R139 earlier-edition source worker test

`ifc-edition-source-worker.test.ts` now passes the exact original Blob to the current `EditionSession.open({})` owner API. Valid BOM, CRLF and comment fixtures retain exact original/no-op bytes and existing edit/undo/redo/cancellation checks. The invalid byte fixture now requires rejection at open as `IfcUtf8Error`, rather than treating a replacement-decoded source as valid.

The test requires `IFC_EDITION_HARNESS_DIR`, `IFC_EDITION_SESSION_SHA256` and `IFC_EDITION_WORKER_SHA256`; both JavaScript assets must match explicit 64-character lowercase pins. It no longer silently loads `edition-source-before`.

Bun build/parse passed `20261228T163651099Z-3154-6hdh6e`. This did not execute the test or launch Chromium. Browser verification and any fresh harness authentication remain with the release owner. No production source changed.

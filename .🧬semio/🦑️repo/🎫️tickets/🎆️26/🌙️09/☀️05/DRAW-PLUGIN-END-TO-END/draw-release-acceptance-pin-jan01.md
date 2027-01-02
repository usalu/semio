# Draw release browser pin and Pages promotion

Pinned Pages navigation called an identifier that was only exported as an alias. JavaScript did not bind that alias locally, so the existing acceptance driver would throw after the browser fetched the page and before it could verify the entry. Navigation now calls the shared entry verifier through its local import. The existing touch release oracle also now supplies the renderer's tap callback and verifies that travelled releases leave it untouched.

| Check | Result |
| --- | --- |
| Browser pin and touch travel | 9 Node tests passed in `20270101T121758269Z-36043-8mzv8e`. |
| Browser network and entry execution | Chromium and WebKit loaded the independently pinned entry and rejected an executed same-length substitution on reload in `20270101T122214921Z-61134-w0h9xx`. These used a loopback fixture. |
| CLI preflight receipt | Preview and wrong-version manifests were refused before browser launch in `20270101T121734982Z-33649-m42p17`. |
| Ordered producer chain | 5 tests passed in `20270101T121610379Z-24894-kv5m1s`. A shared fixture and SQLite oracle exercise pending native work, failed Vite, stale native bytes, changed policy, and a valid pair. |
| Installed Pages custody | 8 tests passed in `20270101T121512708Z-19368-d3p9yh`. The promotion test now checks the installed verifier call and recovery after an interrupted verification without repeating installation. |
| Acceptance invocation and pins | 6 tests passed in `20270101T121451947Z-17220-bgnxdq`. |
| Promotion pin and adoption arguments | 2 tests passed in `20270101T121451956Z-17224-tu5w23`. |
| Source and installed inventory | 10 tests passed in `20270101T121451946Z-17222-u6y90x`. The separate release verifier passed its altered binding, core, asset, boot, entry and receipt refusals in `20270101T121734976Z-33648-hlob7s`. |
| Scoped whitespace | Passed in `20270101T122214905Z-61135-xp3gtv`. |

The release browser driver will reopen the updated JavaScript when it runs. The active native, frontend, acceptance, promotion and regression receipts were confirmed live in `20270101T122214921Z-61136-dhcio0`. Native admission still lacked 1,668 MB for its current request. The Pages checkout holds the preview. The newer Vite configuration evidence is in [the catalog note](draw-vite-config-closure-jan01.md). The one free-looking fleet host had deliberately paused synchronization and an expired readiness record, so it was ineligible for a Draw run. No host configuration or Pages files were changed.

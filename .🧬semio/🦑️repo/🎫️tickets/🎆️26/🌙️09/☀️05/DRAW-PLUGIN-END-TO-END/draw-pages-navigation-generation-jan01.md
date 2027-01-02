# Draw Pages navigation verification

The Pages smoke and upgrade gates now verify the launch HTML, manifest and entry using responses attributed to the same committed main-frame navigation. In the previous upgrade gate, requests from the outgoing page could win the manifest and entry response listeners while the new page was still navigating. A loopback browser fixture reproduced failures with production-shaped traffic in Chromium and WebKit (run `20270101T132330899Z-61614-nrhfcg`).

The shared Pages launch observer tracks requests by browser request identity, clears observations at each new navigation and ignores subframe traffic. Failed or redirected launch requests terminate the check and remove observers. The browser fixture fetches the same pinned URLs from the outgoing page immediately before reload and serves the expected bytes to the new document.

- Thirteen focused Node tests passed in `20270101T132751610Z-92859-1ktuem`.
- Chromium and WebKit passed the browser fixture in `20270101T132751611Z-92857-c9ips0`.
- The installed Draw Pages preview passed authenticated cold launch and reload in Chromium in `20270101T132557120Z-81697-lkxw0l`.
- The historical local preview fixture has a valid inventory but predates the current entry and offline startup contract. A ticket-only diagnostic verified its pinned HTML and entry, but Draw did not reach editor readiness in `20270101T132721984Z-90806-xduvtj`. The current release checks were kept in force.
- At the latest release check, the managed native build and Rust regression were waiting for memory admission. The dependent frontend, acceptance and promotion runs were live, and the Pages checkout still served its preview (`20270101T133022876Z-1874-fu816h`). No production upgrade or promotion was verified in this run.

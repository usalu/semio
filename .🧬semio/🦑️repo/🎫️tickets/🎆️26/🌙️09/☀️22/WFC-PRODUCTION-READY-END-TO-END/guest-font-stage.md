# WFC Guest Font Staging

The canonical producer is the `pack-typst-font-assets` Rust tool used by `semio-os-infinite:fonts`, with locked `typst-assets 0.14.2`. A one-job offline locked build and execution produced 17 validated font entries, 8,757,072 bytes, SHA-256 `05c4bbb7d07a3ee0c77274d546a3a4c5942366ccbc82eedad18b4885aa21fc5a`.

The isolated `wfc-browser-fonts` stage clones the existing exact-component materialization, adds those bytes and reissues the stock activation receipts for all five variants. The complete module digest is `7e14e30839718dca70665e48c2879e3c9375af78dfed0064b05a9b85bbe80c1e`. The normal Vite font route uses a separate products publication root, so the ticket-local fallback serves the exact stage font at that route.

`wfc-font-http-check.ts` verified every receipt's digest and fetched the font through the actual Vite server: HTTP 200, exact length and SHA-256, exit 0. The independent browser run uses `WFC_BROWSER_STAGE=wfc-browser-fonts`.

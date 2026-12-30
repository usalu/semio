# Draw local bundle and Pages release selection

The canonical `browser-build draw release` selects Draw's site contribution and sets `SEMIO_STATIC_SITE=1`. Its Vite output uses the Pages `assets` directory. The explicit local release bundle route deliberately omits static-site mode and uses the managed `🧶️bundles` directory.

Both configurations previously attached the Pages source witness to every Draw React release. The controlled local Vite build reproduced an ENOENT from the witness looking for `assets` even though Vite had produced its local bundle. The selector now attaches the witness only to the Draw React Pages build. The local bundle succeeds in its own layout, and the controlled Pages release still passes inventory, receipt-pinned promotion, and installed-byte verification. Five focused Vite and pack tests passed.

The [touch Back fix](draw-touch-back-dec30.md) uses Draw's actual draft action and preserves its declared arguments, including after a keyboard remap. The 17 mounted gesture-bar and Canvas2d tests passed. An isolated Vite witness compiled the two changed modules plus ten baseline modules, emitting twelve verified chunks with other imports external. A live mobile gesture remains unverified.

The managed build and describe receipts were still live in capacity admission. Their logs show no source capture or compilation yet. The actual Pages checkout remains at the previous preview.

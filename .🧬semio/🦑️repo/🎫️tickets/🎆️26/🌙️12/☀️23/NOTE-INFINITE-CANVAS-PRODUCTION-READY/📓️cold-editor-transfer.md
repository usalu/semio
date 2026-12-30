# Cold Note editor transfer

A new Chromium context opened the desktop Note editor at localhost port 6082 on prototype `ee1d483a4a379b860f6b849a501811100d6ed5a9b7582118af681a7fd0e3cd04`. It detected the first canvas block in 1.45 seconds with no browser failures. By then 37 distinct same-origin resource URLs had finished. Their combined declared Content-Length was 40,959,719 bytes. Playwright reported 39,161,722 nonnegative counted body bytes, with some worker and reused responses yielding zero or unavailable measurements. The two totals measure different properties. Every observed response used identity HTTP encoding. The Note core file itself already contains gzip bytes.

| Resource | Prototype body bytes |
| --- | ---: |
| Main compressed Note core | 24,222,072 |
| React renderer JavaScript | 11,808,883 |
| Note component JavaScript | 823,703 |
| Math renderer JavaScript | 484,219 |
| Emoji webfont | 477,596 |
| Host stylesheet | 417,520 |

The staged inventory also contains four generic engine modules totaling 53,819,758 bytes. None appeared in the startup requests. The Typst font payload and PDF reader/worker also remained out of the startup requests. Reload evidence is separate and checks zero core requests when browser storage is available.

The shared Vite policy enables minification and tree shaking for release. As a sensitivity check, standalone esbuild minification of the exact prototype renderer chunk reduced it to 6,428,477 raw bytes. Local zlib compression yielded 2,388,151 gzip bytes for the original chunk and 1,736,424 for the minified sample. These are size estimates for that chunk alone. The Pages CDN headers, release chunk graph, and internet cold-start timing remain unmeasured.

The guest accounts for most observed transfer. The browser pipeline already includes gzip core delivery and has a release wasm-opt stage. Compare the qualified release fingerprint and its served headers with this prototype measurement before changing format or worker loading. Repeat with `🐍️cold-editor-transfer.mjs`, which keeps separate prototype and release receipts in the generated folder.

### Release gate

Publication now requires a successful cold-editor measurement from the release address and exact candidate fingerprint. The probe records a fresh Chromium context and freezes its observed resource and fault set at the first visible canvas block. Background offline installation no longer holds the measurement open while it fetches the complete site. The qualification gate verifies measured timing and bytes and keeps the measured values for release comparison, without using prototype values as a fixed release budget.

The 11 shared cases cover stale and prototype identity, absent and faulted reports, incomplete or invalid measurements, and an eligible response without a declared Content-Length. AJV independently agreed with all 11 in run `20261227T011050910Z-13969-l971r0`. The combined qualification and deployment suite passed 14/14 in `20261227T011103311Z-14401-y5rbbz`. Exact release transfer is still pending.

The release gate requires a clean measured cold transfer with nonzero known response bytes and consistent identity. The measured byte total is the sum of finished responses observed before the first block becomes visible. It does not account for the partial transfer of requests still in flight, total post-ready offline staging, or a full latency budget across devices. The exact candidate measurement remains pending.

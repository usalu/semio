# Tender development PDF assets

The Tender Vite variant serves the optional `pdf-renderer.js`, `pdf-worker.js` and `pdf-license.txt` assets under its configured base URL. It uses the same asset builder as the standalone Tender site. Assets are built on the first request. The development cache refreshes when the PDF renderer source changes, and a failed build can be retried on the next request.

The routes are available in Vite development mode. The Tender playground’s production shell does not consume the standalone editor’s PDF assets, so its build excludes those payloads. The standalone site’s own build and offline storage remain responsible for its PDF assets.

All five Tender variant tests passed through `repo tools exec node`. The new test mounted the variant’s PDF middleware in a real Vite instance under `/tender-dev/` and requested its assets over loopback HTTP. It verified all three MIME types and byte-for-byte response equality with the shared asset builder, query strings, a bodyless HEAD response and 404s for unmatched routes. This test isolates Vite asset delivery from the mounted Hub playground.

The middleware also passed a strict TypeScript check against the owned build-tool interface and the shared PDF asset declaration.

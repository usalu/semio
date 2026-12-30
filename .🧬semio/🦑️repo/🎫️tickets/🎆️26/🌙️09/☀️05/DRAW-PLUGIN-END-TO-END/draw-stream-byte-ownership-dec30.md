# Draw startup download byte ownership and cancellation

The startup verifier retained streamed chunk views until the complete response arrived. A stream that reused its backing storage overwrote those views before verification. Raw WASM, decoded gzip and published gzip all reproduced a digest mismatch before the fix.

The downloader now copies each chunk into a verification buffer sized to the smaller declared representation. When the response crosses that size, the buffer grows once to the larger declared representation. For an asset with one declared size, this removes the retained whole-file set of chunk views and the later whole-file copy. The response is still length- and digest-checked before caching. The fixtures cover both size orders with independent Node crypto and zlib oracles. No first-visit timing or browser memory measurement was performed.

A second regression reproduced a stalled response body keeping its reader locked after the user chose Open online. Cancellation now cancels the reader with the original reason, releases its lock, and leaves no cache entry. The boot and offline suites passed 62 tests. A controlled Vite release passed staged inventory verification, digest-pinned temporary promotion and installed-byte verification.

The [Pages smoke release pin](pages-smoke-release-pin-dec30.md) checks the selected production manifest before launch and the version and entry received by the browser. The WebKit and other live-browser checks still need the fresh production candidate.

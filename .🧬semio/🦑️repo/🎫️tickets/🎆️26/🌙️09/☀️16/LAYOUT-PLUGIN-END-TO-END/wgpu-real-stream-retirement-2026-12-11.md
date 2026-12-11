# Chromium BYOB Stream Retirement

The production streamAssetResponse declaration was extracted with the pinned TypeScript parser and run in headless Chromium against a real byte ReadableStream and BYOB reader. Source authority was retired after the first actual read, before its bytes could be accepted. The real underlying source cancel began; the stream remained locked and the operation pending while cancellation was held, then cancellation settled, the lock released, and the operation returned AbortError. No asset page was admitted. Run 20261210T232130402Z-84579-09y8th.

Fetch, runtime and Source authority were controlled boundary doubles; this does not establish a mounted renderer or live network journey. The standalone input is wgpu-real-stream-retirement.mjs.

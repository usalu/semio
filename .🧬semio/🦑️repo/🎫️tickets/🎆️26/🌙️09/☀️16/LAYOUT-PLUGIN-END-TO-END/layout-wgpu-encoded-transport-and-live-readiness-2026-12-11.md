# WGPU Encoded Responses and Live Layout Readiness

The actual WGPU asset worker compared decoded Fetch pages with an encoded Content-Length. Loopback identity passed and gzip failed with excess credits in `20261210T232509072Z-97793-v0v3fc`. The WGPU renderer compiler used the same wrong length as a progress denominator. The real Node WebAssembly compiler emitted 529% at its first compressed progress event in `20261210T232738684Z-1628-8yek28`.

Both consumers now share the header interpretation. Known identity responses retain exact byte accounting. Encoded responses and cross-origin responses with a hidden encoding use bounded decoded-byte accounting. Wasm boot reports percent within its own stage when the decoded extent is known, or decoded MiB when it is unknown. The encoded size never grants an exception to the asset credit cap.

The current worker passed identity, gzip and decoded gzip overflow in `20261210T232916693Z-3637-oas6hd`. The actual streamed Wasm compiler passed identity at 100% and gzip at 3 MiB while compiling identical 3,145,743 bytes in `20261210T232843271Z-2921-akqt9x`. Current stream retirement and type checks passed in `20261210T232916698Z-3636-0jv7x3` and `20261210T232916692Z-3635-ojnkgl`. [The Chromium cross-origin gzip check](wgpu-cors-gzip-browser-2026-12-11.md) independently verified the shared helper with a visible encoded length and a hidden Content-Encoding.

The [WGPU publication diagnostic](wgpu-publication-location-2026-12-11.md) now accepts the exact absolute publication path instead of a checkout-specific directory hash. It still requires a genuine current renderer source-cut observation. [React's exact stale actor owner and producer](signed-react-activation-source-2026-12-11.md) remain verified. The current host is under its hard disk minimum and has no current reusable compiled artifact for the full Layout journey.

The one active signed Hub retry in session 76101 passed its initial graph scan and entered managed execution, most recently replaying the native Nx journal. It has not produced the signed fixture completion receipt or a terminal result.

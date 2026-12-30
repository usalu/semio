# WebKit preview proof

Playwright WebKit 27.2 revision 2370 was absent and installed through the exact test package CLI and default browser cache (20261228T121308821Z-15301-pddi90). The ticket harness now selects at most one --firefox or --webkit engine; Chromium remains the default and its CDP touch path remains exclusive. WebKit uses narrow desktop emulation and has separate proof filenames.

One managed root-capacity stage run (1024 MB admitted) passed against exact preview-only build 02c9b0dd3c8c8949 at /, using 390/320 px viewport checks. It exercised German localization, keyboard edits and orbit, accessible descriptions and geometry status, value foreground, per-card reset/focus, no engine/Wasm/GPU requests and interactivity after the loaded page was put offline. The local observation was 322 ms to preview readiness and 573 ms for the full scenario, five requests and 1,224,988 declared response bytes. Distinct screenshots and metrics are under 🗑️generated/proof-02c9b0dd3c8c8949/preview-{2d,3d}-webkit-narrow.png and preview-webkit-landing-metrics.json (inventory receipt 20261228T121351756Z-17245-lm92kj).

This is Playwright WebKit on macOS, with a narrow desktop viewport; it is not native Safari, iOS, touch, editor-runtime, or assistive-technology proof. No Pages installation or build was changed.

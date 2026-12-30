# R295 original stirrup browser evidence

Exact authenticated `r295-auth` inventory SHA-256 `abb899d56623e05029d661e44c79d78f6aba3fb6685e05f2429522374e5bcc02`. Ticket-only tests; no ordinary source or registered tests changed.

Chromium `20261230T020924175Z-51119-wqvvpf`: 2 tests, 11 assertions. Official `reinforcing-stirrup.ifc` SHA-256 `b8905c4bf6dcc18dbb8c0893c3f32327d2e8cff3059f1ee674264afa17267763`: occurrence #221 and mapped type #210 each issue actual canvas surface fills, the selected supplemental directrix issues cyan segments, English and German sampled-surface findings appear, and the original IFC download is byte-identical. Official `reinforcing-assembly.ifc` SHA-256 `4ae0a9b011cd7b56d811afb49ff6aa469466c577ddb52f7ca2693183fa1c645a`: #248 can be isolated, painted and downloaded byte-identically. The painter uses an offscreen canvas, so the instrumentation counts both offscreen and visible canvas work. A focused R294 baseline could not focus #221 due to its missing preview (`20261230T020521004Z-38445-bq37rv`).

Stock Firefox 162.0.1 `20261230T020936267Z-51772-b7ovub` used the same authenticated package and original stirrup, independently exercised the occurrence, selected directrix, mapped type and byte-exact download. Test files are `ifc-stirrup-surface-browser.test.ts`, `ifc-firefox-stirrup-surface.mjs`, and `ifc-firefox-stirrup-run.ts`.

These checks confirm sampled rendering and source retention, not solid union, watertightness or physical volume. The original source has independently documented self-contact in `ifc-stirrup-independent-audit.md`.

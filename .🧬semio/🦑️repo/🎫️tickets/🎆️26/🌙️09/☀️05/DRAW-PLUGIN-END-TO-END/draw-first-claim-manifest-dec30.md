# Release identity when Draw gains its first worker

If a service worker first claims a page after Draw requested its initial manifest, the launcher rechecks the controlling version and entry before importing the application. A changed version, changed entry or detached controller leads through the save-gated recovery flow. Already-controlled tabs with the same worker still request the manifest once. The second request uses the existing bounded manifest fetch.

A separate shared-source change referenced the packed-load protocol before its implementation was present, which prevented the startup suite from importing the packed-load notice. The protocol module now validates deferred core events using the existing canonical schema and the repository's validator. It exposes the command shape used by the notice and rejects invalid stage or error combinations before rendering.

## Verification

- Five first-claim cases failed against the earlier launcher in `20261230T034117067Z-20505-m5znw8`. The current fixtures cover first claims during the cache probe and stylesheet preload, plus matching, changed, and detached ownership. A returning-tab case verifies the single-manifest path.
- The packed protocol import was missing in `20261230T034502716Z-59748-9r3p0i`. The combined startup, service worker, and packed-worker suites passed 185/185 in `20261230T034530471Z-77842-0wal7e`. Nine packed event fixtures compare the repository validation with Ajv.
- Controlled stage, digest-pinned promotion, installed-byte verification and packaged worker checks passed in `20261230T034530463Z-77841-xu9myn`. The fixture is not the Draw production artifact.
- The two-tab protocol now waits for a correlated acceptance before releasing the writer. Tests cover late save completion, missing ready, accept, cancel and handed messages, stale requests, and competing tabs. The focused run passed 27/27 and the mounted library suite passed 99/99. A real Chromium handover remains open. [Handover regression and wire schema verification](draw-handover-long-save-audit-dec30.md)

The installed Pages manifest is still preview `7ab3157cb4d5c4a35cec3f868c097baeac0799fe54b4ff452a0ce70caad09c20`. Both release producers and Chromium remain in host admission.

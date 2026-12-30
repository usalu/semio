# Save-gated recovery during Draw startup

A tab that starts under a known service worker retires its pending startup work when that controller changes. The launcher checks controller ownership immediately before invoking the entry import. When the old import is already in flight, its rejection cannot replace the save-required notice. A registration that finishes after retirement also cannot offer an update over that notice. Duplicate controller transitions share the single automatic save attempt for that retired startup. The visible Reload action can retry after a failed save.

The launcher cannot cancel a JavaScript import that the browser has already begun evaluating. The guards cover initiating the import, late startup outcomes, and late registration offers. The real browser update journey still needs a fresh production build.

## Verification

- Two DOM-backed regressions failed in `20261230T030223123Z-77768-tapi87`. The held-style case reached the old import and the in-flight-import case rejected the launcher while save recovery was active.
- Both cases now verify a single automatic save attempt across two controller transitions, preservation of the save-required notice across late registration, and a successful explicit retry. The older reload tests now simulate an actual change in controller identity.
- Full boot and service worker tests passed 135/135 in `20261230T030840291Z-45625-xsn82e`.
- Controlled staging, receipt-pinned promotion and installed bytes passed in `20261230T030759525Z-18853-94b9kz`. This was a fixture.

The live native, frontend and Chromium sessions remained in the native host queue. The host at 03:09 UTC had −1274 MB admission headroom and the warden was in danger mode. The sole fleet host marked free, g1-m12, had no live readiness record according to `repo fleet why-not-ready g1-m12`. The exact local sessions were retained. No fresh production candidate was installed.

## Browser acceptance harness

The BrowserStore quota case now passes the selected Chromium channel to its persistent context. Spreading the channel string into the options previously left the Playwright default in use, even when the suite requested system Chrome. The test removes its temporary profile when browser launch or a quota assertion fails. The suite parses successfully (`20261230T031004810Z-5742-9oaaax`). The original queued Chromium run will exercise the updated file once admitted.

The PDF browser journey now records animation-frame gaps and observed progress-bar changes during export. These are measurements for the fresh candidate with no invented response-time threshold. [PDF responsiveness notes](draw-acceptance-responsiveness-audit-dec30.md)

## Installed upgrade baseline

The installed site reports preview `7ab3157cb4d5c4a35cec3f868c097baeac0799fe54b4ff452a0ce70caad09c20`. Its 1,230 inventory files, 100,913,901 bytes, matched their exact size and SHA-256 in `20261230T031049205Z-36897-faoqij`. The current release verifier rejects its worker identity. That discrepancy reproduces because this preview's version is SHA-256 of `[kind, files]`, which predates the current worker-body digest in the version payload. It can serve as the old side of an upgrade journey. The current release check remains strict for prospective builds.

## Draw interaction checks

- The library offers Cancel while preparing export bytes. The native file-save handoff stops offering it and reports eventual write errors. The mounted integration and adjacent suites passed 88/88 using real memory-store data and a controlled picker. [Library export verification](draw-library-export-stage-dec30.md)
- An active physical mouse, pen or touch gesture keeps ownership of its own canvas while held. Keyboard cursor gesture keys can resume on release, and a second canvas can still respond independently. The mounted real-session regression failed at `20261230T030819985Z-31274-xoefjh`. Renderer suites passed 25/25 in `20261230T031022083Z-18046-q1m6wj` and mounted host and gesture-bar suites passed 11/11 in `20261230T031038194Z-29176-ygtjxb`. This was a renderer and host simulation without physical-device validation.

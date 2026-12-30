# Receipt-pinned WFC QA order

Static audit on 2026-12-28. No browser or compiler was launched. These commands apply only after a new candidate exists and its full receipt SHA-256 is known; use the same immutable directory and pin throughout. The older `c8a4…554b` receipt predates browser-document enablement and is not evidence for the successor. Each command must finish successfully; a partial, cancelled, or omitted scenario is not a pass. Run serially under available host capacity.

For a POSIX shell, substitute the actual values and export them once:

```sh
CANDIDATE=/absolute/path/to/candidate
PIN=<64-lowercase-hex-receipt-sha256>
TICKET='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️22/WFC-PRODUCTION-READY-END-TO-END'
export CANDIDATE PIN TICKET
export WFC_PACKED_RECEIPT_SHA256="$PIN"
export SEMIO_LANGUAGE=en
```

1. Run the five-route smoke in each supported engine. It checks all manifest file bytes/digests, both locales, 1280 and 390 widths, touch/keyboard navigation, example readiness, reload, Fill/finalization, and changed 2D canvas or solved 3D projection.

```sh
repo tools exec --light bun -- "$TICKET/wfc-packed-smoke.ts" "$CANDIDATE" chromium
repo tools exec --light bun -- "$TICKET/wfc-packed-smoke.ts" "$CANDIDATE" webkit
```

2. Run the full Chromium journey for both locales across all five variants: authoring, example switch, history, solve, pause, step, resume, abort, preview retention and attached-folder reopen. Progress status phase counts can be coarser than individual steps; a missing step/preview witness is a coverage gap that needs diagnosis, not automatic proof of a product fault.

```sh
repo tools exec --light bun -- "$TICKET/wfc-packed-journey.ts" "$CANDIDATE"
repo tools exec --light bun -- "$TICKET/grid2d-packed-png-picker.ts" "$CANDIDATE"
```

The PNG probe checks the pin and every candidate file before and after the real chooser, exact imported pixels and whole-document undo. Its producer imports currently fail at a missing `sitePicturePath` export; the publisher owner is repairing it. Neither this integration check nor a browser acceptance has passed yet.

3. Prove browser-local persistence in all five editors, followed by Grid2D import/reload and two-tab handover. Run both engines and locales if resources allow; the two shown pairs are a minimum cross-engine sample, not the full Cartesian matrix.

```sh
repo tools exec --light bun -- "$TICKET/wfc-packed-all-local-reopen.ts" "$CANDIDATE" "$PIN" chromium en
repo tools exec --light bun -- "$TICKET/wfc-packed-all-local-reopen.ts" "$CANDIDATE" "$PIN" webkit de
repo tools exec --light bun -- "$TICKET/wfc-packed-local-reopen.ts" "$CANDIDATE" "$PIN" chromium
repo tools exec --light bun -- "$TICKET/wfc-packed-local-reopen.ts" "$CANDIDATE" "$PIN" webkit
repo tools exec --light bun -- "$TICKET/grid2d-packed-two-tab.ts" "$CANDIDATE" "$PIN" chromium en
repo tools exec --light bun -- "$TICKET/grid2d-packed-two-tab.ts" "$CANDIDATE" "$PIN" webkit de
```

4. Run automated accessibility and cold/warm startup baselines on both engines. Inspect axe incomplete results manually, and separately exercise keyboard, touch and screen-reader workflows. Startup records pending/unavailable response sizes; they are not a wire-byte total or CDN benchmark. Uncaught page errors now fail the timing run while the measurements remain in its report.

```sh
repo tools exec --light bun -- "$TICKET/wfc-packed-axe.ts" "$CANDIDATE" chromium
repo tools exec --light bun -- "$TICKET/wfc-packed-axe.ts" "$CANDIDATE" webkit
repo tools exec --light bun -- "$TICKET/wfc-packed-startup.ts" "$CANDIDATE" chromium candidate
repo tools exec --light bun -- "$TICKET/wfc-packed-startup.ts" "$CANDIDATE" webkit candidate
```

The smoke and PNG picker verify all manifest files; the startup, axe and full journey check the supplied receipt digest and receipt stability but do not independently rehash every asset. Keep the candidate immutable and run the complete-file verification on the exact pin. These are local Pages-adapter tests, not CDN measurements. Full pointer-driven 3D editing/orbit and progressive-paint semantics, mobile form usability, manual assistive-technology review, offline behavior and multi-device synchronization remain separate evidence gaps. Prior narrow-display, browser-local and lifecycle audits contain the current source findings and limitations.

The smoke, axe and startup probes now accept `firefox` through the repository Playwright adapter, which selects the registered browser cache. The time-travel journey still launches Chromium only. Run these additional checks on the same candidate and pin:

```sh
repo tools exec --light bun -- "$TICKET/wfc-packed-smoke.ts" "$CANDIDATE" firefox
repo tools exec --light bun -- "$TICKET/wfc-packed-axe.ts" "$CANDIDATE" firefox
repo tools exec --light bun -- "$TICKET/wfc-packed-startup.ts" "$CANDIDATE" firefox candidate
```

Firefox narrow tests use the same 390-pixel viewport and `hasTouch`, omitting `isMobile`; they do not prove full mobile-device emulation. The installed Playwright Firefox implementation passes `hasTouch` to its touch override and also forwards `isMobile` to its viewport protocol; the latter is omitted here pending runtime confirmation of mobile emulation support. The three Firefox product runs and actual touch behavior remain unverified. Earlier launch failed before navigation under a different browser-cache lookup. All-local-reopen, two-tab and full time-travel remain Chromium/WebKit or Chromium only.

Harness verification: `wfc-startup-outcome.test.ts` and `wfc-packed-receipt.test.ts` pass 2/2 with Ajv validation. Python hashlib produced the independent receipt vector; SQLite independently agrees with all three startup error outcomes. The integration wrong-pin attempt failed at the upstream publisher import before the guard, so it does not prove end-to-end pin admission yet.

After the publisher repair, the real PNG picker entrypoint reached its receipt guard and rejected a deliberate wrong pin before launching a browser (`20261228T044125898Z-62969-ch3ffo`). The existing staged receipt was `c8a4f9a8d3e96a8941a553b479af3ab4f7a1b878e63b8a748a84bd486d58554b`. This verifies the integration guard only.

Playwright registry environment check: Bun’s default Playwright cache only reported a Chromium executable (`20261228T044531018Z-84017-g3ys57`). The repository adapter selects the pinned cache and found Chromium, WebKit and Firefox executables (`20261228T044631280Z-89286-oh6fhc`). No install was needed and no browser launched in that check.

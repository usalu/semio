# German Draw interchange acceptance

The ordinary German journey on the existing `:6128` host passed all 13 requested sections: four PNG variants, PDF, SVG, DXF, DWG, TXT, JSON, portable archive export, archive import round trip and SVG import. The journey reported `passed`, no final errors and exit status 0. Its format and round-trip assertions ran as written; no clipboard section was selected.

The existing `run-fresh-draw-browser.ts` wrapper ran `journey-io-viewer-28.mjs` directly with the same `IO28_ONLY` list as the English baseline and `DRAW_FRESH_EXISTING_HOST=1`. It checked the staged browser artifact and receipt and all three served core hashes before and after the workload. The exact guest receipt was `b2f84991e90131692cd80a90802ef6f62b04ebcc0a2d40bdd5a4b65c8aa7ed8a`; semantic descriptor `c232bd50049f4106e6689bd626321e1d7e2c3b4b1ada080b24d4711ed9d1ca46`. Bracket status is zero with `verifiedBeforeAndAfter: true`.

Detailed per-section assertions and artifacts are in `🗑️generated/performance-dec10/fresh-german-interop-0702-de/report.json`; receipt/core bracket is `🗑️generated/performance-dec10/fresh-report-german-interop-0702.json`. This verifies the selected normal interchange scenarios, not mid-run export cancellation or the separate medium-raster SVG workload. No product edits or builds were made.

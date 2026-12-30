# Standalone Pages PDF bleed acceptance

The Chromium journey opens the ordinary Standalone Pages Blank example in fresh English and German browser contexts. It uses the public **Add Frame** command to author a charcoal rectangle whose left edge is 6 pt outside trim. The Artifact panel must show exactly one added frame before export. The journey opens **Export PDF** from the command palette, checks the localized **Bleed (pt)** or **Anschnitt (pt)** label, enters 12.5 pt, then downloads a second copy with zero bleed. Outputs and the per-locale progress report are written under the ticket’s generated directory.

The existing PDF bleed oracle has a new standalone mode. Poppler’s `pdfinfo -box` reads MediaBox, TrimBox, and BleedBox from each actual PDF. PDF.js renders each page at 2× and checks paint inside the original trim, dark paint at the overhang outside trim, and white at unpainted points. The zero-bleed copy must have three trim-sized boxes and the same paint at the corresponding trim-local coordinate. Set `SEMIO_PDFINFO` if Poppler is installed outside the command path.

The original mixed-page and Form oracle passed (`20261227T122317825Z-31464-s4yxya`). The standalone writer-fragment check passed all four locale/bleed cases with Poppler and PDF.js (`20261227T122437490Z-36165-foaldb`). The negative control reproduced the old clipped Form and rejected the white pixel in the expected bleed paint (`20261227T122437470Z-36166-exbfxm`). The browser script imported successfully without launching Chromium (`20261227T122437404Z-36167-aicmp6`). The live Chromium interaction and downloaded PDFs remain to be verified after the native proof. The frozen cut and production sources were untouched.

Run after the native proof, using a fresh output tag and a Pages candidate built from the live bleed sources. Pass `--url` instead of `--candidate` for an origin that already serves that build.

```sh
repo tools exec --light --language=en bun -- "$TICKET/pages-pdf-bleed-journey.mjs" --candidate "$LIVE_PAGES" pdf-bleed
repo tools exec --light --language=en node -- "$TICKET/layout-pdf-bleed-oracle.mjs" --standalone "$TICKET/🗑️generated/pdf-bleed"
```

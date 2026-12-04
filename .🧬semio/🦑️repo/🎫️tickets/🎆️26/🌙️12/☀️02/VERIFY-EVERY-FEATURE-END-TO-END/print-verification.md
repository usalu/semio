# Print verification

The canonical `repo run @semio-tech/print:test -- quick` command exited before starting the Print workflow. After source admission, the resident project graph service failed with `Closed original image retirement request required` (reference `adaad3a6`). The independent Studio run reported the same failure. Calling the package script directly through `repo` also refused because it did not receive a parent Script invocation.

The existing Print chart verification function ran directly using Bun, the repository's declared `repository-tooling` provider, and its installed Chromium cache. All 631 quick comparisons passed. The first fallback attempt lacked the provider and completed 630 comparisons with one setup error. Loading the declared provider enabled the remaining real Chromium worker case, which compared plotted points to D3 and verified timer-driven cancellation without partial output.

| Independent suite | Tests | Assertions |
| --- | ---: | ---: |
| Chart SQLite snapshots with Ajv, D3 and Bun SQLite | 8 | 173 |
| PDF representation and operator capture with Ajv, PDF.js, SQLite and gl-matrix | 20 | 234 |

Both suites exited zero. The PDF suite printed a PDF.js standard-font-data warning while the pinned producer test passed. The canonical template build, full gallery compilation and publication remain to be verified.

The exhaustive chart inference run through `repo tools exec bun` passed all 659 comparisons with no failures or setup errors. Tectonic 0.16.9 answered the repository tool registry's version probe. The canonical native Print test target independently returned the same graph-service retirement failure before running its tests. A direct compiler contract attempt passed 11 checks but could not execute the authority-dependent worker checks without a graph-issued parent invocation.

The pinned Tectonic compiler built the current Flyer template after applying the product's source name and reference projection. The original, unprojected filenames reproduced the expected Windows failure to read the content input. The projected compile exited zero and emitted a two-page A4 landscape PDF. Poppler rendered both pages, and visual inspection confirmed the authored cover, color emblem, quote, and Design and Build columns were legible. The PDF had no tag tree. This run covers the first-pass LaTeX document and panel manifest. The managed panel raster pass, publication receipt, and remaining templates still need canonical verification.

The authored German light report also compiled directly from projected inputs. All 12 pages rendered for inspection. The seven photo placements included a single nested image in its intended slot, and Poppler found the contents, appendix, registers, and bibliography. [Report first-pass verification](print-report-first-pass.md)

The light and dark Report templates completed the two-pass panel pipeline locally. Independent raster checks show that only the declared region on page 3 changed. All other pages were pixel-identical, and the original photo placements were preserved. The representation compactor also ran on the first and final outputs in both themes. Canonical managed publication remains open. [Report evidence](print-report-first-pass.md)

## Flyer panel and second pass

The authored Flyer first pass declared panel-1 on page 2. The production panel worker accepted the first-pass PDF and manifest in the light theme, emitted the expected 396 by 642 PNG, and staged the readiness marker. The output SHA-256 is 5722ef9ed20192cda2438db3351b7d7b84fb8e9579c307353a967d558ab1f1ca. The deterministic second Tectonic pass is queued for memory. The independent Poppler and Pillow verifier is syntax-checked and will compare both pages, requiring one embedded panel image, a changed region inside the page 2 panel bounds, and a pixel-identical page 1. No second-pass or publication result is claimed yet.

The first second-pass invocation reached Tectonic and exited before reading the Flyer because the command included an unsupported format-cache option. The corrected invocation uses the production compiler flags for deterministic output and explicit search paths, and retains the original PDF and already staged panel. It is waiting for capacity.

The corrected Flyer second pass exited zero. The four generated font projections matched the authored font bytes by SHA-256. Poppler found one 396 by 642 panel image on page 2 and no images on the original baseline. The independent 85 DPI comparison found page 1 pixel-identical and confined changes on page 2 to bounds [793, 167, 961, 440]. Both rendered pages were visually inspected. This verifies the local light Flyer two-pass workflow, including panel reintegration. Managed publication and PDF tagging remain open.

The production PDF compactor also passed on both Flyer PDFs. Both emitted files were byte-identical to their inputs. The first-pass PDF is 13,616 bytes and the final PDF is 15,589 bytes with SHA-256 `80f3b5f0c1f82c5aa3795898e471e9a3cdedf1eeb4e54b9e337165e03e6a3b5c`. The two pages inspected after the second pass therefore also represent the compactor output.

## Managed Flyer publication run

The graph-owned Flyer-only target has started with cache restoration disabled. It schedules fonts, Tectonic, TeX and generated inputs, then publishes both flyer.pdf and flyer-dark.pdf under @semio-tech/print:build-flyer. The existing managed directory and owner marker date from November 24. They show the expected publication contract and do not establish this run’s outcome. The earlier two-pass panel and PDF proof exercised the light document through direct rendering. The managed target must still reach a clean exit and produce its own artifact pair.

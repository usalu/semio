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

# Draw SVG export after hiding a Trace

The [December 12 mounted replay](draw-release-reconciliation-2026-12-12.md) exported a visible Trace used by a visible Boolean, then stalled after the Trace was hidden. The [native replay](check-draw-export-visibility-dec13.py) ran the exact selector, scene preparation and Boolean sources from the [current Draw composition](🗑️generated/draw-canvas-frame-validation-parity-dec13.zip), with the exact [staged SVG writer](🗑️generated/draw-svg-funded-png-writer-dec12.zip) and the cached native PNG codec. The scene jobs resolved revision-bound raster references and retained the Boolean result when the Trace was hidden directly or beneath an invisible group. The unrelated hidden Trace and hidden image stayed out of the prepared scene. The native run passed both regression tests under reservation in `20261213T013812088Z-5672-zjtfia`.

| Trace visibility | Maximum Work per vector and writer turn | Total SVG Work | SVG bytes |
|---|---:|---:|---:|
| Visible at document root | 1, 7, 4,096 | 433 | 967 |
| Hidden at document root | 1, 7, 4,096 | 385 | 736 |
| Hidden by an ancestor | 1, 7, 4,096 | 387 | 736 |

The Boolean result retained area 5 and one contour in all cases. Outputs within each row were byte-identical across grants. Both hidden cases produced the same bytes. The [independent SVG check](check-draw-export-visibility-dec13.mjs) parsed the XML with Saxes, decoded the raster with Sharp and compared all 1,280 composed pixels per case in Sharp and Chromium 158. It drew the visible Trace reference from source raster cells and assembled the Boolean and image from the neutral fixtures. The browser check passed in `20261213T013916032Z-6538-o0j59f`. The [verified output archive](🗑️generated/draw-export-visibility-proof-dec13.zip) contains all nine SVGs and the fixture digest. Its SHA-256 is `ec4880918c80c0dc3f519c2049be639c24cd574101808b6d439252a8abba973b`.

The replay created fresh document snapshots and jobs for each visibility state and used an 8 MiB Rust test-thread stack and cached supporting libraries. The caps apply to vector preparation and the SVG writer, while the initial selector admission used a larger grant. Persistence, mounted export dispatch, live cancellation and the complete revised PNG composition still need a signed, source-matched guest. Chromium rendered the SVG outputs. No shared source or worker processes changed.

The [WGPU metadata audit](wgpu-frame-host-metadata-dec13.md) identified a separate input correctness gap in the current Draw composition. The painter can accept an active utility in a validated frame while host input still reads its committed predecessor. The [redraw audit](wgpu-stable-layers-cache-audit.md) identified repeated base parsing and hashing. Both audits describe the shared validation seam and the mount ownership required before retaining parsed geometry. Neither audit exercised the complete mounted host.

The [worker memory admission candidate](worker-memory-coordinator-convergence-dec13.md) passed 32 scoped tests against the captured coordinator source. Fleet rollout and real process-tree enforcement across hosts remain unverified. Local native verification continued under memory reservation. The current fleet check found zero Ready workers, and local managed disk remained below the full guest build's admission floor.

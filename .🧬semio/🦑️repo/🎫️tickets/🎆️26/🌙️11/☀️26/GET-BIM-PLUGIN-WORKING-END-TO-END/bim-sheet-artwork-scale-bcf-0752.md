# BIM Sheet artwork, scale gestures and BCF import

## Drawing preview

The Sheet renderer cached a complete layer string under a key that included the changing gesture overlay. Every moved pointer sample rebuilt placed drawings, re-applied their paper transforms and crop, and re-encoded sheet marks. It now caches encoded artwork for the shown sheet and composes only the current tool, selection and gesture around that artwork. Layer order remains tool metadata, paper, each view's underlay and linework, sheet marks and findings, selection, then gesture. The cache key still binds the active sheet, drawing revision, locale, terminology and underlays. Provisional or faulted inference bypasses caching.

[The exact artwork source layer](bim-sheet-artwork-layer-0747.json) retains the pre-existing underlay and raster paths of the release parent. The composer sends the same Canvas2D layer format and allocates its final buffer once, after encoding the dynamic tail.

The native tests compare composed arrays against render records for tool and selection changes, escaped overlay text, empty localized sheets, and ordering with a placed underlay. The [focused Rust and SQLite check](bim-sheet-artwork-check.py) compiled and exercised the exact live and release composer and selector functions, using a stub for the framework JSON value. Both agreed with SQLite for all four frames in run 20261230T074758301Z-97125-ix38f1.

## Scale and import

[The scale gesture fix](bim-sheet-scale-handle-layer-0748.json) prevents clicks near the scale handle from snapping the viewport, and makes resize displacement relative to the actual grab point. [The horizontal-motion correction](bim-sheet-scale-motion-layer-0751.json) also handles vertical-only movement and returning to the start at a nonstandard scale. The exact focused Rust harness and independent Python oracle passed eight shared vectors in 20261230T075130659Z-41339-etatju. The full gesture crate remains unrun.

[The BCF import change](bim-bcf-case-fragment-0747.md) canonicalizes UUID lookup and parent linkage, covering repeat import with uppercase GUIDs while preserving stable authored IDs. The two-file release projection reuses the existing BCF input and ZIP writer. The independent ZIP, UUID and SQLite checks passed, and the native completeness fixture remains unrun.

## Candidate status

The composed `🗑️generated/sheet-draft-0752.json` contains 65 exact source paths, 18 guest and 47 host. Its SHA-256 is `9d77ead465404c4be13ed7d7c3c46d384c02faf3123846a686b6cbf0d0e8412e`. The project schema, object digests and TypeScript/JSON syntax passed in 20261230T075209242Z-49474-7zm34k. Tree-sitter parsed all seven final Rust files changed across the work in 20261230T075209246Z-49475-7qpwp5. The final draft's focused acceptance, shell, preview, cache and provenance suite passed 132 tests and 378 assertions in 20261230T075304249Z-60766-g8nhnq. A separate source review confirmed approximate allocation and order and found no concrete cache freshness regression.

The frozen resolver progressed to item 11/254, WFC grid2d bridge. The authenticated request 8d17e0594020cc37b974c070f973b43f was raised. Readback **16674**, resolver **35779**, viewport **53583** and mounted ShellHost **61578** are active. The graph-demand suite **39269** returned `not-run=capacity` and the registered formatter **61785** timed out before admission. The latest host sample showed roughly 17.2 GB free, hard disk watermark, and negative governed memory headroom. The only reported free fleet machine was receive-only with unsealed publication, and the readiness query could not read the store.

The 65-path artifact is a reviewed source draft. It still needs native compilation, browser and visual acceptance, and the measured release speed gate. The local Pages descriptor still hashes to `4064e1a5e144c07498fbaa7794eed5c209fbae519c459a2f0e556d3738a1d17a`. There is no newly verified Pages bundle in the delivery checkout.

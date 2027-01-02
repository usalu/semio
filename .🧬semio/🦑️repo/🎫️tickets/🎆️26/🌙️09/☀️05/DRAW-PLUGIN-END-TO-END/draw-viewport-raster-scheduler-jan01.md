# Draw viewport-priority raster decoding

Visible image previews now take slots from offscreen work even when another visible decode is already running. A scene replacement can start new work while cancelled browser promises settle. The canvas admits four current decodes and eight outstanding promises total, so a sequence of replacements cannot keep increasing decode pressure. Settled cancelled work frees capacity without publishing pixels.

Two neutral scheduler scenarios reproduced the prior behavior in `20270101T111308871Z-32477-3zz446`. SQLite independently checks which rows are visible and how many initial, replacement and queued requests fit. The raster, camera and effect suite passed 17 tests in `20270101T111443581Z-42627-wd4mtv`, including immediate progressive paint and retirement of detached work. The original-image suite passed 19 tests and the adjacent input suite passed 35. These checks use controlled decode promises; they establish scheduling and ownership, and browser timing remains part of production acceptance.

[SVG image-pattern tile opacity](svg-pattern-tile-opacity.md) composes tile and paint opacity in both importers. The TypeScript importer passed 129 tests, including the independent Sharp case. The Rust regression remains unrun. [Cross-root Boolean duplication](duplicate-boolean-jan01.md) has a paid graph traversal for the borrowed operand overlay. Authentication of both sources, retained integration and native verification remain pending.

The ordered release chain remained live at `20270101T111413404Z-39347-8ysu68`. Native capacity admission is still pending. The Pages checkout holds its previous preview.

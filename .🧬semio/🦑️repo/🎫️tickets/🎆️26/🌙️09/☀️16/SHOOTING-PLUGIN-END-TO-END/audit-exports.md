# Export audit: semio 3D to 2D at http://127.0.0.1:60400/

Read-only audit. No source file changed. Scripts, models, outputs and logs live in `🗑️generated/audit-exports/` (`audit.mjs`, `scale.mjs`, `analyze.mjs`, `make-models.mjs`, `models/`, `out/`).

Sheet under test: 210 x 297 mm, 300 dpi, scale 1:50, orthographic, Follow scene framing.

## Coverage

- Done: Default Base Icon (`out/icon/`), all 4 style/section combinations, each in SVG, PNG and PDF (24 files).
- Partly done: Hexagonal Cut Concrete Forest Left (`out/hex/`), 15 of 24 files before the run was stopped on request. Not analysed beyond the numeric checks below.
- Not done: cube-with-hole OBJ and bracket STL (models written in `models/`, not imported or exported). `scale.mjs` (scale 1:50/1:100/1:500/fits and Fit model) was written but not run.
- Not done visually: PDFs (checked by numbers only), PNG and SVG of the hex example (checked by numbers only).
- Visually looked at: icon SVG (`view/icon-line-nosec-svg.png`, `view/icon-tones-nosec-svg.png`), icon Inspector (`out/icon/icon-line-nosec-panel.png`).

## Seen (observed in files or screen)

### 1. Scale 1:50 not visibly applied, drawing cropped by the sheet (high)
- Repro: `bun audit.mjs icon` (or Example "Default Base Icon", Format SVG, Width 210 / Height 297 mm, Resolution 300, Projection Orthographic, Scale 50, Framing Follow scene). Export SVG.
- Seen: the icon fills and overflows the whole 210 mm sheet; the SVG viewBox is -1240.5 -1754.5 2481 3509, and the visible-lines path coordinates run to the sheet edge (`view/icon-line-nosec-svg.png`). The PNG of line drawing has 1% inked pixels, so the drawing is almost all cropped or a few stray lines.
- Suspected: scale is ignored with Follow scene, or model units are not mm. Not confirmed; `scale.mjs` is the test for this.

### 2. Hidden line preset outputs no hidden lines (high)
- Repro: icon, Style preset "Hidden line", Section none, Format SVG.
- Seen: `out/icon/icon-hidden-nosec.svg` has groups `fills` and `visible-lines` only. No hidden-lines group and zero `dasharray` in every hidden-line file (icon and hex). Same for the cut variant.
- Expected: hidden edges present and dashed.

### 3. Tones and Shaded fill styles have no effect (high)
- Repro: icon, Style preset "Hidden line", Fill style Tones (or Shaded), Export SVG.
- Seen: `icon-tones-nosec.svg`, `icon-shaded-nosec.svg` and `icon-hidden-nosec.svg` are byte-identical (same SHA prefix b1b52bb20a). The same holds for the cut variants (67effc6e7e). The fill is a flat `#ffffff` polygon, no tones or shading. The harness also timed out waiting for the preview to change after "fill style", consistent with no output change.
- Suspected cause: "Face fills" is Off in the panel (`icon-line-nosec-panel.png` shows Face fills Off), so Fill style is silently ignored. Not verified: turn Face fills On and re-export.
- Note: "Tones" and "Shaded" are fill styles, not style presets. The style presets are only Line drawing, Hidden line and Custom.

### 4. Sheet size is off by one pixel and not exactly 210 x 297 mm (medium)
- Seen in every SVG: width="210.058mm" height="297.095mm", viewBox 2481 x 3509. PNG 2481 x 3509 px with density 300.
- Expected at 300 dpi: 2480 x 3508 px, 210.0 x 297.0 mm.
- Seen in PDF: MediaBox 595.44 x 842.16 pt, expected 595.28 x 841.89 pt (A4).
- The Inspector also shows Width (mm) 210,058 and Height (mm) 297 (`icon-line-nosec-panel.png`), so the mm field and the file disagree.

### 5. Background layer gives inconsistent PNG background (medium)
- Seen: "Background layer" shows On in the Inspector for the line-drawing shot, yet `icon-line-nosec.png` and `icon-line-cutx.png` have a transparent corner (0,0,0,0). `icon-hidden-*`, `icon-tones-*`, `icon-shaded-*` PNGs have a white corner (255,255,255,255). The line-drawing SVG has no background element at all.
- Expected: the chosen background (On/Off) is reflected the same way in SVG, PNG and PDF.

### 6. Duplicate segments in the hex example (medium, from numbers, not visually confirmed)
- Seen: `hex-hidden-cutx.svg` 2 duplicate segments, `hex-hidden-nosec.svg` 1, `hex-tones-nosec.svg` 1, `hex-line-cutx.svg` 1. Icon outputs have 0.
- Analysis: `analyze.mjs` compares endpoints (order-insensitive) inside the SVG.

### 7. Slow steps (medium)
- Seen timings (`out/*/timings.json`): sheet change 2.3 to 4.2 s, label change about 4 s, PNG export 1.1 to 3.9 s, SVG export about 1 s, cold boot 8 to 39 s.
- Expected: changes under 1 s for a small drawing, per the CLAUDE.md immediacy rule.
- Harness-only artefacts, not app bugs: the 120 s "preview did not change" entries in `icon/timings.json` are no-op changes (style or fill already set). They do not indicate a slow app except as in finding 3.

### 8. Console and network
- Seen: no `console.error`, `pageerror` or `requestfailed` in the icon run (`out/icon/console.txt` is empty). Only GPU `ReadPixels` performance warnings in the probe.

## Suspected (not verified)

- Cut section (Vertical cut along X) is not inspected visually. Icon cut PNG has 46% ink, which may be an overflowing cut.
- Cube and bracket models are written in metres (cube 0.5 m, 0.2 m hole; bracket 0.2 x 0.1 x 0.15 m). At 1:50 the cube should be 10 mm wide on the sheet, which is a clean scale test once imported. Not run.
- "Plan (1 m above the lowest point)" is a bad default for models under 1 m tall; it would produce an empty section. Not tested.
- File names follow the shot label only. Repeating a label in a session would make the browser add "(1)" to the name. Not observed (labels were unique), so low risk.
- PDFs have no text or images, which is expected for vectors, but I did not view them.

## Reproduction

1. Serve or confirm the app at http://127.0.0.1:60400/.
2. `cd 🗑️generated/audit-exports && bun audit.mjs icon` (replace `icon` with `hex`, `cube` or `bracket`; `cube` and `bracket` need `node make-models.mjs` first).
3. Inspect `out/<subject>/`, then `bun analyze.mjs` for the numeric table.
4. Scale test: `bun scale.mjs` (not run yet).

## Ten most important
1. Scale 1:50 not visibly applied; drawing overflows the sheet and is cropped (icon, Follow scene).
2. Hidden line preset emits no hidden lines and no dashes.
3. Tones and Shaded produce output identical to Hidden line (likely Face fills Off).
4. Sheet is 2481 x 3509 px / 210.058 x 297.095 mm, not 2480 x 3508 / 210 x 297; PDF mediaBox also off.
5. Background layer On gives transparent PNG for line drawing, white for the others.
6. Duplicate segments in hex SVGs.
7. Sheet and label changes take 2 to 4 s, PNG export up to 3.9 s (over the 1 s limit).
8. Cold boot 8 to 39 s.
9. Cut section and hex visuals not verified.
10. Cube and bracket exports not yet run; scale test not run.

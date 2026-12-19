# Glass: Nearly Opaque and Strongly Blurred

Framework decision in `🖱️ui/🎨️styling/🔣️.json` (`levels`), projected to every renderer.

## Values (alpha = 1 - k*step, blur = k*step px)

| Knob | Before | After |
| --- | --- | --- |
| glassAlphaStep | 0.12 | 0.03 |
| glassBlurStepPx | 8 | 10 |
| veilAlpha | 0.4 | 0.86 |
| veilBlurPx | 8 | 24 |
| shadeStepPercent | 5 | 3.5 |
| hoverStepPercent | 12 | 10 |

| Level k | Alpha before | Alpha after | Blur before | Blur after |
| --- | --- | --- | --- | --- |
| base 0 | 1.00 | 1.00 | 0 | 0 |
| window 1 | 0.88 | 0.97 | 8 | 10 |
| pane 2 | 0.76 | 0.94 | 16 | 20 |
| panel 3 | 0.64 | 0.91 | 24 | 30 |
| dialog 4 | 0.52 | 0.88 | 32 | 40 |
| menu 5 | 0.40 | 0.85 | 40 | 50 |

Measured in the dev page (computed style, device power normal): panel 0.91 / 30px, dialog 0.88 / 40px, menu 0.85 / 50px, veil 0.86 / 24px, saturate 1.45 unchanged. Device-power low and reduced transparency keep their opaque fallbacks (the pane reports low by default; I cleared the attribute on the page DOM only to measure).

## Contrast adjustments

With the opaque glass, the menu surface (25 % shade toward foreground) plus the hover mix pushed status inks and dark muted to 3.7-4.2:1 (27 failures: 24 ink pairs on menu over base/window, light and dark, rest and hover). No threshold lowered, no pair excluded, inks untouched. Fix at the design-system source: level ladder compressed (shade 5 to 3.5 %, menu now 17.5 %) and hover 12 to 10 %. Worst pair now 4.67:1 (dark error ink on menu hover). Level hexes light: f7f3e3 edeadb e3e1d3 d9d8cb cfcfc3 c5c6bb; dark: 001117 04171d 0a1e23 122429 1a2b2f 213235.

Consumers updated to the new ladder: print LaTeX token sheet regenerated, `semio-viz-theme.sty` chrome fallbacks, print chip fixtures and the 0.108 shown-share constant (now 0.027), the pinned level hex snapshots in `🧪️levels-oklabmix`. Also fixed a pre-existing stale assertion in `🧪️generated-freshness` (`chip_row_height` lives in the handwritten theme component, not the generated Rust).

Regenerated (generator `generateStylingArtifacts` driven directly, since `repo run ...:generate` failed with "Case-sensitive host filesystem required for a directory partition"): palette css, palette-theme css, tokens ts/rs/py/C#. Rust and Python token sources and the wgpu inks read the same tokens; Rust consumers use the constants symbolically.

## Results

- Styling suite (`vt.sh` on styling, `🧪️tests/🎚️config/🟦️.ts`): 5 files, 369/369 pass, incl. generated-freshness.
- `cargo test -p semio-ui-styling`: pass. The larger wgpu crates were not rebuilt (constants only, no literals found).
- Course `design-tokens` and `contrast-states`: 45/45 pass.
- Print token-paints test (`repo test-file`): 24/24 pass.
- Visual: home page 1440 light, walkthrough over the page (veil hides the page behind), 390 dark home. No 504 / outdated-dep error seen. Popover and settings dialog were not opened separately; their levels (menu, dialog) were measured numerically.

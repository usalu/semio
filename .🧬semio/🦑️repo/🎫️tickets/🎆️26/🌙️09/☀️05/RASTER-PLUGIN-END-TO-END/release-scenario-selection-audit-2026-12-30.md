# Release scenario selection audit

Two current normal desktop Chrome paths can be omitted from the release scenario list without a failure:

1. `site/raster-release-browser.ts:814` includes **SVG chooser and native drop** only when `RASTER_SVG_GATE=1`, even when `fullRelease` is true. The declared Raster chooser now includes SVG and `vectorPicture`; `site/raster-svg-gate.ts` contains the real chooser/drop and refusal checks. A full-release run without that environment variable does not exercise this advertised route. Run it explicitly against the exact candidate or include it in the mandatory schedule after its current candidate has passed.
2. `site/raster-release-browser.ts:874–877` includes **Keyboard layer rename** only when `RASTER_KEYBOARD_RENAME=1`, also independently of `fullRelease`. Its existing `site/raster-keyboard-rename-gate.ts` supplies a focused keyboard workflow. A normal full-release run can therefore pass without exercising that editing path. Run it explicitly or add it to the mandatory scenario list once its acceptance policy is decided.

These are coverage gaps, not evidence that either product feature fails. Blend preview is already selected for `fullRelease` at lines 870–873; shape and text are unconditional. `RASTER_SCENARIOS` intentionally filters the list, so filtered diagnostics must not be reported as a complete release gate. No browser or harness modification was performed.

# Optional 2D SVG smoke

`poc-smoke.mjs <assembled-site> --svg` first runs the existing 2D geometry gate and then opens the actual Export Drawing command, selects SVG Drawing, waits for a successful browser download, and verifies its filename and edited 34-unit geometry with the authored `verifyEditedDemoSvgV1` oracle. `--initial-example` can be combined with `--svg` in either flag order. The default and initial-example geometry gates publish their original evidence before the optional SVG stage.

The SVG stage uses distinct `2d-svg-*` or `2d-initial-svg-*` filenames in the existing build-specific proof directory. It records the downloaded SVG, stage timing and transfer inventory on success; on failure it records bounded stage timings, visible page text, browser errors and the failure. This receipt covers only the selected 2D export, not the full release acceptance.

Validation: `repo tools exec --light node -- --check <ticket>/poc-smoke.mjs` passed. A standalone Node assertion of the argument parser passed five supported modes and four invalid modes. No Chromium, site build or compiler was run; the actual download and its verifier remain unexecuted in this change.

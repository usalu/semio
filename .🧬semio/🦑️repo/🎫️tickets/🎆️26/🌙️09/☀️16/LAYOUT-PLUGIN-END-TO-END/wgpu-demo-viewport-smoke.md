# WGPU Demo Viewport Smoke

Set SEMIO_WGPU_SMOKE=demo-viewport on the existing published-browser proof command, retaining its reservation and four artifact proof arguments. The proof checks served worker, renderer, every proved Layout module and favicon before starting the distinct Demo driver. With the variable absent, the existing large-sheet driver remains the default.

The driver boots fresh Demo, checks Artifact IDs, selects its content page, exports SVG, closes Actions, then calls verifyLargeViewport for wheel and middle-button movement. It checks the same Blueprint, changed semantic camera, changed stable painted pixels, unchanged Artifact IDs, and equal parsed content-page SVG after gestures. Demo has two pages, so SVG equality proves content-page rendering equality and does not prove full-document equality. No Inspector is opened and this smoke does not satisfy the large-sheet gate.

Python source parsed with Python AST and both JavaScript files parsed with Bun Transpiler. An attempted bun --check unexpectedly executed the scripts: the journey launched Chromium and failed with connection refused; no server or Cargo build was started. No successful live viewport result is claimed.

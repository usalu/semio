# Draw matte paint and release verification

A luminance mask filled with opaque black previously picked the artwork even though the same authored SVG rendered transparent. The red test reproduced the point hit in 20261230T174914846Z-5760-8b2mxp. The neutral fixture also covers white luminance, black alpha, transparent alpha and transparent luminance. Sharp verifies which cases render visible artwork independently.

TypeScript prepared picking and scene framing now omit a matte contribution when the path only uses solid paint that cannot contribute alpha or luminance in its mode. A potentially colored inner shadow is kept conservative. Gradients, images, and overlap between matte members still rely on conservative paint coverage. The complete scene query and scene view suites passed 23 tests and 88,868 assertions in 20261230T175015242Z-42071-5fejeh. This includes the masked rectangle and lasso regressions. Rust shares the authored fixture; the native tests have not run against the current source.

The prior browser acceptance and promotion observers exited after a 15-second receipt-read timeout. Their replacements use the retry behavior covered by the watcher tests. Acceptance 20261230T174859363Z-99411-2yibzk is pinned to candidate stage 20261230T152658052Z-23011-9jqxfg. Promotion 20261230T174914836Z-5759-4am0b8 is pinned to that replacement acceptance.

At 17:50 UTC the two production producers were still waiting for host recovery and the capacity ledger. The stage had no production candidate, and both replacement observers were running. The Pages checkout manifest still identified the preview.

The native masked crossing, enclosing, and lasso paths now share the existing prepared scene contours and neutral fixtures. The release checker requires source evidence for the native scene view, query, crossing and lasso modules. The release source, staging, acceptance and promotion contract suites passed 11 tests. These check the release gates independently of the still-pending browser acceptance.

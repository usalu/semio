# Bitmap held/live component closure preflight

The bounded `wfc-native-site-component-closure-check.ts` invoked the real `localSiteComponentSelectionV1` on the held source and live worktree. Both produced the exact declared component list `["wfc"]` for Bitmap. The held snapshot metadata identifies the full digest `1aa4d8714abe4c6160414204a75be618cf3e812e6ca57869a6ce714e1013761d` and the live workspace as origin. This checks selection identity, not component build success or receipt validity.

The native selection and planner tests passed 5/5, 76 assertions (`20261229T140729455Z-88751-ok92j6`). The current WFC shell-route and disposable static-local publication/promotion fixtures passed. Their publication pin is synthetic and cannot establish a release candidate. No Rust build, browser or real Pages write was started here.

After the component owner verifies a successful receipt for that exact full digest, the existing handoff command is:

`SEMIO_LANGUAGE=en SEMIO_BUILD_MODE=release repo dev browser-site bitmap release --component-source=1aa4d8714abe4c6160414204a75be618cf3e812e6ca57869a6ce714e1013761d`

Use the output path returned by that successful invocation as the publisher's `--build`, with the WFC contribution, all five variants and a ticket-generated candidate as described in [the scoped catalog handoff](wfc-scoped-catalog-audit.md). Compute the actual candidate receipt digest and run the pinned browser acceptance before any promotion. No output directory, receipt or browser result is inferred from this preflight.

# Layers UI arena fixture

Fleet run 20261226T202857539Z-31411-idwqp1 compiled the Layers test target and failed first in the colour-section test when UI value allocation required a registered Source. The direct `window_body` helper built the panel before the projection helper could establish its own fixture context.

The shared helper now admits `semio_plugin::artifact_app_laws::FixtureUiArena` before building the ViewModel and panel and holds it through `project_and_retire_fixture_tree`. This is the existing registered, nested fixture mechanism, covering every direct `window_body` caller. The separate mounted app test already uses the app fixture. Product colour binding is unchanged.

A remote-only `repo test-file` request for the Layers test file was started; its result is pending. This change has not yet been compiled or validated by native tests.

At 20:46 UTC the color-panel test was also strengthened to inspect the actual projected hex input for a `commit` binding to `paintColor`. The fixture now checks the behavior behind the earlier browser pixel failure. The updated Rust test parses under the pinned rustfmt. Its latest native status depends on whether the queued run captures the promoted test edit.

The same registered arena now surrounds the other Lowpoly fixtures that construct UI trees directly before passing them to a projection helper: the Artifact panel's tree laws, both panel accessibility/input laws, failed-load localization, and operation progress. The scope lasts through retirement of each fixture tree. The four edited Rust source files parsed successfully with the pinned formatter in run `20261226T205203173Z-16607-7t5elj`. Native execution is pending.

The remote-only request returned a tool error: `timed out awaiting tools/call after 300s` (cell g53:28). The session-opening log is 20261226T204412738Z-85877-az1mr5; no terminal test log, worker receipt or source snapshot for PID 85888 was found. The request began after the arena change and before the 20:46 hex Commit assertion, but no captured source witness establishes which version reached a worker. Neither change is validated by that request. No replacement was launched.

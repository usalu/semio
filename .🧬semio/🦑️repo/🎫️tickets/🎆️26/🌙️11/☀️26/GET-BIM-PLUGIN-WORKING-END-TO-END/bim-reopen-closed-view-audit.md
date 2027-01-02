# Closed-view acceptance

The mandatory Outliner and marker reopening checks could pass without closing their existing Section window: the shared close helper silently skipped a missing close button, and the Outliner check only verified a visible Section afterward. The helper now requires the existing tab and close control, clicks it, and waits for both the tab and its surface to detach before any reopen action. The existing hidden-Plan caller receives the same stricter check.

Focused fake-driver cases reject a missing close control, retained tab and retained surface. The Schedule composer now verifies and applies the exact old-to-new close-helper change in addition to the prior Workbench composition, and retains the original reviewed Schedule Place overlay. Both browser profiles and focused acceptance tests passed 47 tests in `20270101T102605833Z-97721-xijyuf`; the deterministic composition run was `20270101T102553149Z-97510-bob8xg`. The updated combined Schedule overlay is `43089655c455e8eb67c352c3c3c901dddb0e9bd2c55ea35435ea56d04969ec39`.

No mounted browser test ran. Actual close and re-open rendering must still be established by the release browser acceptance run.

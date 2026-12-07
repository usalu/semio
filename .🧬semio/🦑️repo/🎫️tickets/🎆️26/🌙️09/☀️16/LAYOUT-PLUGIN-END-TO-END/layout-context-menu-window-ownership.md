# Layout canvas context and page windows

Artifact panel page rows now pass a concrete window ID through the existing window action route. The target is the last-focused live canvas, the addressed live canvas if focus is stale, or Blueprint followed by the available Preview. When no eligible canvas exists, no page-setting entry is emitted. Preflight reuses the same canvas targeting helper.

Preview canvas context uses the actual Preview window kind or the semantic Preview surface. It emits no editor selection or edit entries even if Blueprint has a live selection. Preview page and camera remain available through its window options.

Five page-routing cases and three Preview routes passed the independent SQLite fixture. The test exercises menu assembly through the registered Rust app, with actual native execution and Chromium still pending. The current browser publication captured an earlier source cut.

## Browser acceptance

The `editor-selection` Chromium journey now sets Blueprint and Preview to Page 1, focuses Preview, and chooses Active page from Page 2's Artifact row menu. It waits for the published Preview option to become Page 2 and checks Blueprint is still on Page 1 and the shared document rows are unchanged. The journey restores Preview to Page 1 before testing Delete Selection. Its publication proof includes the context menu owner along with the Editor registration and app implementation. Node syntax and all four controlled publication cases passed. The active browser build uses a source cut predating this routing fix.

The React shell builds the panel context-menu request with the registered window roster and the last-focused window ID. The shared menu renderer forwards the plugin-authored argument object and adds only menu-point data, preserving the explicit `windowId` to dispatch. This source check covers the mapper; the browser journey still verifies actual action routing and publication.

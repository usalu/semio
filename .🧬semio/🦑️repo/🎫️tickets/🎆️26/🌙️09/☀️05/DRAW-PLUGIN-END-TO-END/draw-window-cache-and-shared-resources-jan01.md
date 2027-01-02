# Viewer projection cache, window close, and shared canvas resources

The Draw viewer now keys mounted canvas records by the exact authored source, visible build, and captured frame. Camera moves check that key before measuring the artboard or serializing records. The standalone preview has no mounted authority and projects directly. Closing a viewer instance clears its own entries from the bounded cache.

The Draw editor now detaches its window cache as part of the mounted instance close. The editor keeps the retiring state until its controlled teardown is empty. The first funded step detaches the mounted visual, and the closing cache rejects new projections for the same instance while its records retire. The neutral native fixture covers a denied close, two closing windows, an unaffected instance, eventual emptiness, and one detach. The framework's [shared chunk ownership](window-manifest-retirement-work.md) enables the manifest to retire under the same close path without copying the String payload. Manifest creation and replacement during live rendering still use their existing synchronous allocation paths.

Shared content pages now count their referencing records. Removing one composite content reference preserves pages still used by a different composite, and inserting the same full reference twice does not add another ownership record. The framework regression uses two references that share their first resource page.

| Check | Result |
| --- | --- |
| Viewer, close, and shared resource fixtures | Matched the [SQLite oracle](test-draw-window-cache-and-resource-jan01.py) in `20270101T083639233Z-56064-1apsnz` |
| Draw limits | Zero overages in session `1492` |
| Rust grammar | 36 sources checked, no new diagnostics, `20270101T083639239Z-56065-eoc164` |
| Release source policy | Six passed in `20270101T083639232Z-56063-ngianu` |
| Locked workspace manifest discovery | 60 package manifests and the editor cache test feature resolved in `20270101T083721453Z-13850-y1zj8n` |
| Scoped whitespace | Passed in `20270101T083721456Z-13849-e58wep` |

The TypeScript [funded prior-owner reuse](ts-funded-scene-pixel-reuse.md) passed 148 scene tests, 13 owner tests, and 25 paint tests. The 64×64 fixture used 25,010 semantic units cold and 4,200 with a prior owner. The current TypeScript producer API requires callers to pass that owner explicitly.

The framework and Draw native retirement tests have no execution verdict. The earlier outline test observation expired before a verdict. The five release jobs and full locked metadata query remained live at 08:37 UTC, `20270101T083721453Z-13848-q2ukfj`. Local capacity still held the producers and no new candidate reached signed browser acceptance. The Pages checkout contains the prior preview.

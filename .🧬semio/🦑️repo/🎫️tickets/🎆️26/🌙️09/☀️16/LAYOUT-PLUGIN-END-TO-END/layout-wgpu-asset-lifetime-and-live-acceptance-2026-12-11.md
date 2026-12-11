# WGPU Reference Image Retirement and Layout Acceptance

## WGPU resource ownership

The frame worker now closes each decoded reference bitmap even when its Source retires between completion of the browser decoder and the worker continuation. The ownership guard runs within bitmap cleanup. Retired results do not publish rows or seal the asset. The exact production pump failed before repair in `20261210T231648471Z-75782-oipk1x`; worker decode, page fallback and current completion all passed in `20261210T232037260Z-83386-a8lv4b`. [The Chromium bitmap check](wgpu-real-bitmap-retirement-2026-12-11.md) independently verified closure of actual browser bitmaps on both decode paths.

Unfinished asset bodies now settle cancellation before releasing a BYOB lock or retrying. This covers retirement before reader admission, invalid response bounds and retirement during a read. A normally exhausted stream is released without cancellation. Freshly owned BYOB pages are kept directly for reference-image assembly after the synchronous Rust copy, eliminating a second page allocation. The worker fixture exposed the cancellation and extra-copy failures in `20261210T231747016Z-76977-3ixs1b` and `20261210T232026445Z-83146-qxh33l`. Six actual-source cases passed in `20261210T232037259Z-83385-7rtfm6`, and the workspace TypeScript compiler accepted the extracted production BYOB boundary in `20261210T232234412Z-85705-j0rxhm`. [The Chromium BYOB check](wgpu-real-stream-retirement-2026-12-11.md) verified that the actual reader stays locked until cancellation settles and publishes no retired bytes.

## Canvas, Package and live acceptance

[Canvas original progress](canvas-original-progress-watchdog-2026-12-11.md) now travels from the real Store handler through the Backbone codec to the React port. Strictly advancing verification for the exact opening operation extends its inactivity deadline. A page read and cancellation keep their separate bounds. The focused crossed suite passed 14 cases with controlled Hub and Worker endpoints.

The [Package browser launcher](package-browser-readiness-2026-12-11.md) now requires same-tab capability staging. The [picked-image Package oracle](package-picked-orphan-oracle-2026-12-11.md) rejects extra unreferenced asset members. Those acceptance checks passed focused fixtures. Live prerequisites are still missing as shown by [the React and WGPU readiness check](current-layout-surface-readiness-2026-12-11.md).

The original signed Hub run `20261210T215951085Z-38921-0q5kuq` ended with a stale plan failure in execution and 58 relevant worktree files changed during the run. The narrower retry `20261210T231924163Z-81826-0do7l5` uses the real signed target with dependency builds excluded. After waiting for a local graph-pool slot, the active session 76101 began seeding owner facts from the graph memo. No live signed or compiled Layout product journey has passed.

# Draw post-commit image custody

Portable import commits the archive and references before broadcasting a change. If the BroadcastChannel is closed, posting can throw after commit. The old code returned failure to its caller, which released images it believed were held for an uncommitted import. The result was a visible saved archive with missing images.

The store now treats sending a change notification to another tab as advisory after commit. Local subscribers still receive the notification and the result reflects the successful commit. A regression using a real closed BroadcastChannel first showed the persisted archive and missing image, then passed with the image retained, the correct local notification, and a byte-identical exported file. This exercised the browser-compatible channel with the in-memory record store and a blob custody double.

The focused browser-store run passed all 68 tests, including reserved identity collisions, concurrent deletion, writer presence, and import/export image custody. The isolated Vite compiler passed all ten witnessed source entries. Browser acceptance and production Pages installation remain pending the full managed Draw WASM and frontend builds. The remote native companion request is alive and still checking its managed Rust tools.

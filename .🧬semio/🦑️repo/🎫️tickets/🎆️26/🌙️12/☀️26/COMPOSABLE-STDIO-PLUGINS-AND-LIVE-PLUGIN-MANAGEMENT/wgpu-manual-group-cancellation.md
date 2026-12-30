# Browser WGPU manual group cancellation

Manual group cancellation previously aborted the current staged reload but released Worker reservations only when its pending preparation resumed. A new manual group could immediately fail with `plugin-reload.lifecycle-busy`. The Worker cancellation door now invokes the existing idempotent staged cancellation synchronously after aborting, releasing reservations while retaining detached cleanup custody for late candidates. Lazy install cancellation remains a separate operation.

The canonical emitted Worker Chromium fixture held a real Store descriptor fetch. Before the fix, canceling that manual group and immediately starting another produced `plugin-reload.lifecycle-busy`; after the fix the second group staged before the held fetch was released, and the original operation rejected. The same fixture retained its cross-tab, mixed Store and actor checks. Emitted Worker SHA-256: `9dec63115891a43ef46b3a225d94f51e249bddb0583164cf5b695938bd456955`. The Worker staging suite passed all 24 cases, including detached cleanup custody and separate install/reload cancellation.

The Chromium fixture does not mount compiled wasm Shell or execute a guest. No managed compiler build was started.

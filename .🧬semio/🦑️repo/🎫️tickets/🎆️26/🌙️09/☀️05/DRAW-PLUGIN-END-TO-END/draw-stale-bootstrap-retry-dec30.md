# Draw first-start retry across a deployment

The first startup download retains one exact release manifest. If an asset disappears or arrives with a different digest while a new version goes live, retrying that fixed inventory can fail again. A controlled fixture reproduced the retry staying on the old inventory for 404, 410, and digest failures.

For a versioned release, Try again now reloads the launch page after those failures through the existing save barrier. A 503 or transport error still retries the same download in place, and the Open online action remains available. The neutral fixture verifies the save barrier is requested before navigation and that ordinary retries do not reload. All 75 launcher and offline tests passed. A controlled release passed independent inventory checks, temporary digest-pinned promotion, and installed-byte verification.

The [keyboard Escape fix](draw-keyboard-escape-dec30.md) routes Escape to Draw's draft cancellation handler instead of committing the draft through the generic cursor. The Canvas2d keyboard-cursor suite passed 66 mounted tests. The native undo-history behavior still needs a live release run.

The [managed evidence recheck](draw-managed-evidence-custody-dec30.md) confirms the exact build and browser receipts are still live in admission. The shared archive integration is progressing, but consumer calls still reference methods absent from the root store. The Pages checkout remains at the previous preview.

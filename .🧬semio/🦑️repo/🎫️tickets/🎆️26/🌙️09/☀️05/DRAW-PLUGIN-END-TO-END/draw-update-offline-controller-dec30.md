# Offline status during a Draw update

An open tab keeps offline status tied to the service worker that controlled the shell it loaded. The first claim can establish that owner. If the known controller changes or detaches during manifest loading, the launcher takes the existing save-gated recovery path before importing the entry. A replacement after startup clears retiring offline readiness, progress and pause state. The replacement cannot mark the old view ready, trigger an offline refill through it, or overwrite its save-required notice.

Activation claims scoped tabs before pruning obsolete release-hash entries. This closes the explicit order where cleanup started while the old worker still controlled open tabs. The test verifies application call order, scoped cleanup and preservation of the active cache. It does not measure survival of in-flight requests across browser activation. [Clients.claim](https://developer.mozilla.org/en-US/docs/Web/API/Clients/claim) · [Service worker lifecycle](https://developer.mozilla.org/en-US/docs/Web/API/Service_Worker_API/Using_Service_Workers)

## Verification

- Mounted boot regressions failed before controller ownership in `20261230T025625421Z-21796-twnmir`. The detach case failed against the initial controller-change fix in `20261230T025840401Z-18478-qephj8`.
- Activation regression failed before changing claim order in `20261230T025750723Z-82388-lxlure`.
- The full boot and service worker suites passed 133 tests in `20261230T025854757Z-28356-d8kc26`. They include the real loopback manifest timeout and request cancellation.
- The controlled staging fixture passed release verification, digest-pinned promotion and installed-byte verification in `20261230T025854749Z-28357-j40fm5`.

The fresh native and frontend producers and the real Chromium store run remain in the local capacity queue. The staging run used a fixture destination. The existing Pages preview is still installed.

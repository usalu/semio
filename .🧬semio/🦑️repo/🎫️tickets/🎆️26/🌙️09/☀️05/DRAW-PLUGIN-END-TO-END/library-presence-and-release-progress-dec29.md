# Draw library and release checks

The document library now updates its “Open in another tab” status when a writer acquires or releases its document lock. The existing tab channel sends invalidations and the library queries Web Locks for current state. Release is broadcast after the lock callback settles. The view coalesces overlapping queries, ignores an older snapshot, and refreshes on focus for tabs that disappeared without sending an event.

The latest exact mounted React suite passed 30 tests. It exercised an already mounted library through another tab claiming and releasing its document, refusal to delete while held, success after release, and coalescing while a stale presence result is pending. The separate Bun fixture used real BroadcastChannel instances with a deterministic lock manager and passed along with the deletion-lock suite. Production browser validation remains pending.

Related source checks passed for bilingual deletion refusal, concurrent takeover and purge, and recovery copies that retain image data. The raster crop oracle passed using an asymmetric PNG and an independent Sharp extraction. Its mounted crop interaction still needs a current Draw runtime.

Browser-pack now verifies Draw's current native receipt and witnessed Vite inputs before staging and when preparation ends. It publishes the promotion receipt after custody has settled. The native scan is cancellable and reports progress. Thirteen focused checks and a fixture using the real Vite compiler, staging, digest-pinned promotion, and independent installed-byte verification passed.

The managed native/WASM and Vite jobs continued waiting for host memory admission after the focused checks. No fresh full Draw artifact has been accepted or installed. The Pages checkout holds preview `7ab3157cb4d5c4a35cec3f868c097baeac0799fe54b4ff452a0ce70caad09c20`. The open ticket still needs a fresh production build, browser acceptance, and verified installation.

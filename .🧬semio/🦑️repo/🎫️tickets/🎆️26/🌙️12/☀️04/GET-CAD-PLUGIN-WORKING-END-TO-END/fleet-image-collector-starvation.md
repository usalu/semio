# Fleet Cache-Image Collector Starvation

The ready sidecar runs the isolated fleet `cache-images` collector, which launches the worker's `repo cache gc`. It previously forwarded the parent's environment without selecting background mode. The cache command therefore chose foreground image retirement and could queue an exclusive image lease ahead of real readers, as observed in the active run. A separate direct `repo cache gc` remains explicit foreground maintenance.

The fleet collector now forces `SEMIO_CACHE_BACKGROUND=1` in its child environment, even when its parent explicitly contains a different value. The existing cache-image retirement policy interprets this as idle mode with a zero-drain lease attempt; its safety checks, bounded execution, accounting and cancellation remain in place. The regression was first observed failing and now passes with a language-neutral three-case fixture and independent SQLite oracle. The full focused cache-image suite passed 12 tests and 63 assertions.

The already-running collector inherited its original environment and cannot receive this change retroactively. It can settle under its existing wait/cancellation policy or after its existing holders release; no running process was stopped or altered during this fix. A newly launched collector must use the updated source to get idle behavior.

# Image import without an operation receipt

The live picker used a deliberately empty terminal observer when a required guest receipt was absent. Its wait could only finish when the document owner disappeared. A failed observer registration similarly left the operation pending.

A missing or zero operation ID now refuses the required picker step immediately and reports an unconfirmed import. A failed subscription settles unconfirmed and requests cancellation of the known operation. The existing scoped recovery sends its abort rather than proceeding to the next pick step. A registered observer still waits for the exact operation after its advisory deadline or a cancellation request, preserving the existing guard against reusing an uncertain transaction.

The missing and failed subscriptions reproduced the pending result in `20261228T155550679Z-40380-ib09b3`. Both import suites passed 17 cases in live `20261228T155723351Z-42772-e2y0hm`, including the advisory and matching terminal cases using Vitest fake timers. The older private standalone source has no version of this required terminal helper. No packed actor or browser rerun was performed.

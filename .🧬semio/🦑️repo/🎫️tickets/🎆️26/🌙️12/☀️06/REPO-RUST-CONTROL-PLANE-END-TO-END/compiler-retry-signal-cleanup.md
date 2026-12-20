# Compiler Retry Backoff Cancellation

The signed release repeatedly reached the Rust dispatch compiler’s parent-memory limit. Its wrapper releases Cargo’s unit locks after the bounded admission wait and the production runner retries. The release fallback and contained component build paths use the same production retry helper, which deliberately allows long waits for temporary capacity pressure. Each elapsed backoff in that helper previously left an abort listener and its timer closure attached to the long-lived production signal. An already-aborted signal also waited out the timer.

The default backoff now exits immediately when signalled before the timer starts. A single completion path clears the timer and detaches the listener after either elapsed time or cancellation. The existing cancellation check owns the verdict. The admission policy, retry delay and compiler unit locks retain their existing semantics.

The neutral fixture records five observations covering normal elapsed time, cancellation during backoff and cancellation before backoff. SQLite independently derived the expected listener counts. The real Bun retry test reproduced two residual listeners before the fix. After the fix all 11 tests passed with 37 assertions and the early cancellation returned without another timer interval. Scoped whitespace passed.

The listener leak was reproduced in isolation. The event-time evidence from the original macOS Codex pause cannot attribute that pause to this leak. The current installer was captured before this change. Its recurring wait and capacity evidence remain tracked in [Install evidence](dec20-install-terminal.md).

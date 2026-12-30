# Cargo provenance admission gate

The missing component-pass import now resolves to a dependency-free admission gate. Concurrent producers share access; observations exclude producers and other observations. FIFO admission blocks later producers behind a waiting observation. Queued requests can be aborted, and release closures are idempotent.

The caller schedules provenance work at the end of `runAdmittedPass` without awaiting it; the outer `finally` releases the pass producer after that callback returns. Reclaim depends on provenance completion. This ordering avoids a direct self-deadlock with the exclusive observation.

Validation: managed light Node test passed two tests covering producer concurrency, FIFO exclusion, duplicate release, queued cancellation and pre-aborted requests. An independent SQLite query computed the producer and observation admission groups in the JSON trace and matched the contract. The full native build remains for the main task to verify.

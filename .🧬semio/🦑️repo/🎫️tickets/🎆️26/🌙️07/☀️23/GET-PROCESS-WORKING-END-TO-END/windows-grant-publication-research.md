# Windows Grant Publication

The Windows Ready failure was an `EBUSY` during atomic replacement of a host-capacity grant `.format` sidecar. The sidecar is required by the ledger reader to identify the grant schema: an absent or invalid sidecar causes the row to be classified as foreign, so it cannot safely be discarded as presentation data.

The live shared source already contains `writeGrantV1`, which stages each complete record and retries Windows sharing conflicts on the same rename while checking cancellation and ledger custody. It publishes the format before the grant, and propagates non-sharing or exhausted errors. This source was already present when this investigation began; no overlapping source edits were made.

The focused `publication.test.ts` passed with seven fixture scenarios and 105 assertions, using an independent SQLite retry oracle. It covers injected `EBUSY` and `EPERM` on format, `EACCES` on grant, retry exhaustion, cancellation, custody loss, Linux permission failure, and missing-file failure. Windows execution and worker recovery have not been independently observed.

# Fresh compiler lane for a refused frozen release preflight

The native release preflight checks a held checkout through the pooled compiler lane. The actual release build uses an independent product lane keyed to the exact held source and authored recipe. The custody refusal happened before the managed Cargo check or the product build started.

The retained Cargo check now retries once through the existing fresh pooled lane after the typed `failed / caching.cargo.previous-lane-custody-is-unresolved` refusal, provided the old lane body never entered and cancellation has not started. The retry stays inside the same retained compiler store and original Cargo check admission. The pooled claim checks physical absence of a proposed new lane before any pruning or entry, including a colliding randomly generated ID. The old target keeps its missing marker and existing bytes. Release lock, held source, product lane, receipt, and executable signature checks still run on the original release path.

Seven JSON/SQLite policy cases covered successful warm admission, exact retry, a second failure, an error after entry, cancellation, an unrelated error, and an untyped lookalike. The existing physical retention suite covered preserved unresolved and conflicting old lanes, canonical evidence publication, and refusal to label pre-existing output as newly produced. The final combined run exited zero with 16 passed and 104 assertions. One physical case took 14 seconds on this host and passed with a 20-second test timeout after its default five-second run timed out. Focused whitespace checks passed.

No readiness launch, cache modification outside test fixtures, or intervention on managed workloads was performed.

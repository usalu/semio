# History field ceiling

The previous six-case preview run reached Rust compilation and failed because both document archive and window configuration referenced the absent `HistoryReadLimits::MAXIMUM_FIELDS`. The existing authored `DOCUMENT` policy and multiple consumers already use 128, and the receiving decoder applies the limit to a record's present fields. The shared type now names that same 128 ceiling and `DOCUMENT` consumes it, preserving the existing policy without widening either caller.

The schema states the policy and neutral fixtures exercise 1, 128 and 129 fields. Ajv and SQLite independently checked those boundaries (20261227T041745163Z-61376-55amlr). A Rust test reads the same fixture, but compilation has not been rerun because the newly observed fleet store-read module is missing and causes source producers to stop.

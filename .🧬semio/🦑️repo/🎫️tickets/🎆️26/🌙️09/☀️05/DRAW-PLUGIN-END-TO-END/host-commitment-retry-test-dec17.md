# Host Commitment Retry Regression

The schema-backed neutral retry fixture covers an empty journal, another target, exact unbound reuse, changed amount and an already-bound target. A SQLite query independently derives each outcome. The existing issuer mock now models the target writer lock, nested ledger lock, writer proof and journal read, including release ordering on uncertain publication.

Repo-admitted 512 MiB/one-core Bun run `20261217T115354210Z-60423-sc4os0` passed all seven commitment tests and 114 assertions. No live setup or mount was attempted.

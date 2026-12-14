# Warden booked descendant attribution — 2026-12-13

The observed capped script footprint included a separately booked child before that child was added as its own Warden subject. The regression reproduced a 4,683 MiB parent where an authenticated 3,683 MiB child should leave 1,000 MiB charged to the parent.

The live source now subtracts rows belonging to a separately booked descendant from an otherwise ungranted capped parent only when the child grant has a positive birth matching the current process observation. Existing classified subjects stop attribution, so their subtrees are not subtracted twice; infrastructure, missing or mismatched birth, unbooked children, uncapped subjects and granted parents retain their existing handling. The separately booked child remains a subject with its real grant. Host ledger and admission policy were not changed.

The focused test was red before the change and passed afterward (3 tests, 9 assertions); an independent SQLite recursive subtree query agreed with the neutral vector. Existing Warden containment passed 9 tests and 58 assertions, and scoped limits passed. This is source-level validation; the live Warden was not restarted. The prior parent tree signal scope is unchanged: if the parent independently exceeds its own cap, its tree signal can still reach a booked descendant. The change does not claim independent signal isolation.

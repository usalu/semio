# Idle Release Reexport

The managed installer compiled 521 artifact messages and then failed because the admission crate referenced `semio_framework_capacity_ledger::IdleRelease`, while the canonical public type existed in the ledger’s private receipt module but was absent from its public reexport list. The existing type is now reexported directly, preserving its identity and policy behavior.

The existing TypeScript reclaim suite passed 17 tests / 20 assertions, including holder release and busy-holder retention. The gate root `repo limits` check reports an existing unrelated debug `eprintln!` at line 39 and a near-limit test unit; this edit did not touch it. Rust compilation remains pending in the next managed installer.

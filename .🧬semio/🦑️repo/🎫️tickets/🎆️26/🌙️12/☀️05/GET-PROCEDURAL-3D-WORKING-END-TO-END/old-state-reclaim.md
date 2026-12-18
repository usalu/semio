# Old State Reclaim Audit

The old Library machine state is separate from the active case-sensitive volume. Its dependency partition contains cache material alongside live generation pointers and receipts, so deleting its complete contents would bypass custody and invalidate metadata.

The native Cargo collector supports a scoped store: repo cache gc --area=cargo-unit-hashes --store=/Users/ueli/Library/Caches/semio/state/3f08bbea/b/r/m/u --bytes --dry-run --reclaim=2147483648, with SEMIO_MACHINE_STATE_DIRECTORY set to that old state. The live TypeScript collectNativeCargoV1 constructs these arguments; the native unit-hashes parser accepts them and delegates --help to general help. The actual installed binary and reclaimable bytes must be checked before applying. This collector observes active lanes and leases. No deletion or collector run was performed in this audit.

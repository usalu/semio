# Atomic WAL Admission

The authenticated atomic decoder already rejects an empty actor, empty mutation identities and repeated mutation identities. The shared AtomicWalEdit admission check previously accepted those facts even though it is used for engine submission, lifecycle recovery, ledger tails and replica replay. It now checks those decoder invariants and descriptor bounds before allocating a bounded set of at most 8192 row IDs. Existing document, actor and transaction equality checks remain in force.

The existing actual atomic-media replay test now feeds six language-neutral cases to shared admission and relay: valid, empty actor, empty mutation identity, duplicate identity, foreign document and foreign actor. The SQLite constraint oracle in ATOMIC-WAL-ADMISSION-ORACLE.py independently passed all six cases. Registered rustfmt parsed the Rust sources and reported existing formatting differences. Cargo tests were not run because workspace dependencies remain unavailable.

This step hardens the existing one-document original edit owner. It does not create child genesis, grant authorization or implement cross-document commit and recovery.

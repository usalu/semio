# Capacity Protocol Workspace Ownership

The root Cargo workspace listed a nonexistent standalone host-capacity decision protocol package. The live decision crate owns the protocol and its policy logic directly, and does not depend on the missing package. The unmounted protocol source differs from the current decision owner, including its schema and backing-pressure handling. The nonexistent workspace member was removed; the live decision implementation was left intact.

The TOML and SQLite ownership check `capacity-protocol-owner-test.py` failed on the stale member in run `20261217T003542097Z-15887-afb1w0` and passed all four checks in `20261217T003608767Z-16162-2sp3xt`. These are structural checks, not a native behavioral test.

The focused decoder test retried in `20261217T003608838Z-16192-0j0r3o` passed this manifest gate but stopped before compilation: the transient-preparation-law member reaches an absent OS plugin declaration job projection Cargo package through its dependency chain. No Rust test ran.

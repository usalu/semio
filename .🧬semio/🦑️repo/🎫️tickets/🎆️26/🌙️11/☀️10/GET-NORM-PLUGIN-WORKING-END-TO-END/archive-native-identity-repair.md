# Mounted Archive Native Identity Repair

DIN capture TKI69T reported E0308 because mounted archive authority stored decoder identity as two u64 values, while StepContext exposes the opaque NativeAllocationIdentity plus recipient u64. Document media already depends on the owning native-owned package. The document replacement vocabulary now defines and exports one MountedArchiveAuthority using that exact native type; archive load, replacement and envelope admission share the same alias. NativeAllocationIdentity derives Copy, Eq and PartialEq and no numeric identity is substituted. No Cargo manifest or lock changed.

The neutral structural and SQLite law archive-native-identity-law.py failed before the repair in 20261220T211506530Z-75570-2dc6ow and passed afterward in 20261220T211540938Z-76723-lfz6sk. Pinned nightly rustfmt parsed all four changed files in 20261220T211623945Z-78874-zy3k9v. These checks do not replace the exact native compiler run, which the coordinator owns.

# Retained release parent booking authority

The signed release run `20261220T141629288Z-75923-ehr7zo` for `64f337d0c2b9` reached the native Cargo check and failed with E0599 in the capacity command's borrowed Cargo launch. Its scope call used `parent_booking_observer()` even though the typed Cargo port already expects `Option<ParentBookingAuthority>`.

Updated the three native consumers in the capacity command, retained Cargo release, and retained Cargo test to call `CommandScope::parent_booking_authority()`. The existing scope accessor first verifies the live admission. BorrowRuntime supplies its physically checked parent observer and, when available, the supplemental authority tied to the same parent. The existing Cargo launch and broker retain their original use of that object. The owned runtime supplies no authority where it has no parent. The checker still returns a scope error on a stopped or invalid reservation. No ledger, grant, scheduler, or receipt policy changed.

Pinned Rustfmt parsed the three files with the actual Rust 2021 edition in `20261220T142901030Z-99565-r8jkgh`. The static typed owner/caller audit passed in `20261220T142912078Z-99830-mi74fw` and found no remaining use of the stale scope call in the repo build tree. Signed installation and the post-fix Cargo compile were left to the release coordinator.

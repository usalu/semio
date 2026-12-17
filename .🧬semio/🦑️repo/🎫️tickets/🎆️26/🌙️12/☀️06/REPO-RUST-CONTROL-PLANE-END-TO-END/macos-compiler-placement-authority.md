# macOS Compiler Partition Placement

The current checkout overlay cannot issue a case-sensitive compiler partition. Its declared seed uses `hdiutil create` with `-fs APFS`. Its readiness decision reads the image's presence, a distinct device at the mount, and overlay marker contents. The returned ready value is a path. The observation carries no case proof, repository compiler purpose, or partition lease authority. Reuse can return a cached path, and marker maintenance can detach and reattach the overlay image. The checkout owner cannot attest a durable compiler backing merely by returning its overlay path.

The Rust compiler backing is authored at `.cache/b/r` with a 96 GiB partition charge. Both managed and Rust budget owners bind the strict Rust envelope to that relative directory. The regular compiler mount remains `.cache/b/r/m`. The held lease is keyed to the canonical Rust directory in the command's original lease namespace. An absolute overlay target or a path escaping the checkout is rejected by the published budget reader. Setting the machine state directory projects the machine's cache as a whole and does not issue a compiler-only placement.

The macOS operating-system primitives exist in the Native storage code. The controlled image attach runner has a machine-wide queued slot, cancellation, and a hold deadline. The Native image kick protocol can create a temporary case-sensitive APFS sibling volume after tracing its own image and APFS container. Fresh directory allocation already includes an actual two-name filesystem probe. The current storage registry declares only the directory-partition backend. None of the three primitives authorizes a persistent fresh Rust-domain filesystem placement.

## Smallest production slice

Issue one Darwin compiler substrate under the original repository Rust partition owner. Use the existing canonical partition directory and its existing `native-fixed-image:<directory>` exclusive custody. Keep the compiler data root and the original lease namespace at their authored paths. Select a dedicated cache-owned sparse backing outside the covered mountpoint through a closed declaration, with its allocation charged once to the Rust budget. The checkout-overlay home volume supplies neither the mount identity nor its quota for this issuance.

Place the issuance before a fresh `fixed.dir` birth and before the existing persistent-state opener captures that directory's physical identity. Under the existing writer admission, require an empty canonical partition placeholder and fix the backing location to the same original workspace. Reuse the Native bounded attach lane, prove the exact backing-to-mount association with physical identities, and run the actual directory case probe under issued write custody. A durable placement receipt needs to bind the original workspace, Rust partition, backing identity, mount identity, and case proof. Existing readers and recovery then need to validate that receipt before using the directory anchor. The ordinary allocator can subsequently use the case-sensitive filesystem for both of its same-device directories.

A first production slice should cover fresh issuance and exact reuse, plus refusal on wrong workspace or role, any already published backing at the destination, displaced physical identity, fold alias, cancellation, and attach failure. The managed and Rust readers need the same fixture contract. Existing backing replacement requires its own retirement custody.

| Verification | Repo run | Outcome |
| --- | --- | --- |
| Machine partition declaration and storage inventory | `20261217T012020709Z-72137-vo8400` | Located the authored Rust role, native reader, and canonical relative path |
| Checkout volume policy, readiness, and Rust budget cross-check | `20261217T012047140Z-72422-jyg7er` | Observed the APFS create argument and the separate strict compiler directory binding |
| Native attach admission and actual case proof primitives | `20261217T012235004Z-73981-85sjir` | Found temporary APFS case-sensitive mechanics and the two-name probe |
| Authored policy boundary and independent SQLite oracle | `20261217T012306507Z-74308-w8g7ah` | 15 assertions passed without touching a volume |

This slice produced the authority audit and reproducer. Production placement remains pending the compiler substrate owner and receipt. No host mount, overlay inspection, cache mutation, or full build was attempted.

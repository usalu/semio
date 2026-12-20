# 🩹 First Errors of `semio-framework-repo-cargo-lanes` (tests)

Workspace `Cargo.toml`, revision `tree-20261219T0000`, checked on g1-m13 at 2026-12-19T11:03:38Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-framework-repo-cargo-unit-hashes-policy -p semio-framework-repo-cargo-unit-hashes-relief -p semio-framework-repo-cargo-gc-once -p semio-framework-repo-cargo-lanes -p semio-framework-repo-cargo-broker -p semio-framework-repo-cargo-spill -p semio-framework-repo-cargo-receipts -p semio-framework-repo-command-new -p semio-framework-repo-cargo-request -p semio-framework-repo-profile -p semio-framework-repo-build-catalogue -p semio-framework-repo-remote-cache-staleness -p semio-framework-repo-remote-cache-status -p semio-framework-repo-fleet-sealed -p semio-framework-repo-fleet-http -p semio-framework-repo-fleet-tls -p semio-framework-repo-fleet-identity -p semio-framework-repo-remote-execution-status -p semio-framework-repo-fleet-output -p semio-framework-repo-fleet-readiness -p semio-framework-repo-capacity-command -p semio-framework-repo-disk-admission -p semio-repo-build-profile -p semio-framework-repo-sealed-status`

## Error 1 (🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛤️lanes/🧪️tests/🏊️pool/🦀️.rs:558)

```text
error[E0425]: cannot find function `host_disk_for_placement` in module `super`
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛤️lanes/🧪️tests/🏊️pool/🦀️.rs:558:23
    |
558 |     assert_eq!(super::host_disk_for_placement(&floor, None, || Some(90)), None);
    |                       ^^^^^^^^^^^^^^^^^^^^^^^ not found in `super`
```

## Error 2 (🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛤️lanes/🧪️tests/🏊️pool/🦀️.rs:560)

```text
error[E0425]: cannot find function `host_disk_for_placement` in module `super`
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛤️lanes/🧪️tests/🏊️pool/🦀️.rs:560:23
    |
560 |     assert_eq!(super::host_disk_for_placement(&floor, Some(published), || Some(80)), Some(super::HostDisk { free_bytes: 80, floor_b...
    |                       ^^^^^^^^^^^^^^^^^^^^^^^ not found in `super`
```

## Error 3 (🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛤️lanes/🧪️tests/🏊️pool/🦀️.rs:561)

```text
error[E0425]: cannot find function `host_disk_for_placement` in module `super`
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛤️lanes/🧪️tests/🏊️pool/🦀️.rs:561:23
    |
561 |     assert_eq!(super::host_disk_for_placement(&floor, Some(published), || Some(120)), Some(published));
    |                       ^^^^^^^^^^^^^^^^^^^^^^^ not found in `super`
```

## Error 4 (🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛤️lanes/🧪️tests/🏊️pool/🦀️.rs:562)

```text
error[E0425]: cannot find function `host_disk_for_placement` in module `super`
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛤️lanes/🧪️tests/🏊️pool/🦀️.rs:562:23
    |
562 |     assert_eq!(super::host_disk_for_placement(&floor, None, || Some(70)), Some(super::HostDisk { free_bytes: 70, floor_bytes: 20 }));
    |                       ^^^^^^^^^^^^^^^^^^^^^^^ not found in `super`
```

## Error 5 (🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛤️lanes/🧪️tests/🏊️pool/🦀️.rs:563)

```text
error[E0425]: cannot find function `host_disk_for_placement` in module `super`
   --> 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛤️lanes/🧪️tests/🏊️pool/🦀️.rs:563:23
    |
563 |     assert_eq!(super::host_disk_for_placement(&floor, None, || None), Some(super::HostDisk { free_bytes: 0, floor_bytes: 20 }));
    |                       ^^^^^^^^^^^^^^^^^^^^^^^ not found in `super`
```

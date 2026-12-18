# Compiler Case Substrate

Darwin compiler policy requires a directory partition with caseMode sensitive. The compiler checks the anchor parent and retains exact platform binding, custody and rechecks. Default Library on case-insensitive APFS fails. Machine state placement selects checkout, Library or a whole explicitly declared state directory; it does not provision case-sensitive backing.

Only directory-partition is registered in the current builtin storage composition. Existing macOS image modules are not a selected provisioning backend. A durable per-Rust-partition design needs a schema-declared case-sensitive volume provisioner, with an independent persistent backing and lease outside its mount, identity and capacity receipts, and retained mount custody enclosing the existing directory partition for its entire life. A mount only at the inner data path will not satisfy the existing anchor-parent check. Preserve all rechecks and the case guard; do not move existing caches or active leases.

Relevant tests live in directory partition and shared-read test owners, and in image attach, backing, detach and sparse test owners. New fixture laws must cover first birth, reuse, concurrent opens, lost or wrong mount, restart, case sensitivity, cancellation and safe retirement. The separate manually mounted case-sensitive state is an experiment, not zero-touch provisioning.

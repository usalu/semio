# Fleet Overlay Snapshot Custody

The fleet overlay collector and explicit fleet clean share a base with the immutable source snapshot namespace. The actual snapshot policy names that namespace `s`; live snapshot lanes such as `s/repo-3` and `s/repo-4` live below it. The former overlay dry-run classified `s` as an aged removable overlay once its root aged six hours, and the explicit cleaner could remove it when checkout and store paths did not happen to be inside it. The two Linux previews observed `s` as young and returned zero bytes, so neither preview removed it.

The shared cleaner now derives the protected top-level name from the snapshot policy and compares it case-insensitively, guarding both `s` and `S` on case-insensitive systems. Both explicit cleanup and the fleet overlay collector apply that guard; dry-run reports it protected with unknown size represented by zero and does not walk the snapshot tree. The namespace is guarded regardless of age or which stores are supplied.

The real isolated collector test failed against the former code and passes after the change, exercising dry-run, actual cleanup in its temporary fixture, and explicit cleanup. It includes a schema-validated four-case neutral fixture independently checked with SQLite. The prior explicit cleanup law also passes. No actual fleet cleanup was started.

This closes the shared source-snapshot namespace defect only. Other names have a separate unresolved lifetime problem: local land overlays use a private sibling lock, while remote worker `w-*` overlays are swept by age without an equivalent authoritative shared lease. A positive aged-overlay preview does not establish that these are inactive; it reports bounded logical bytes, not inode counts or a measured inode recovery.

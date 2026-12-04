# Process runtime state and build ownership

Recorded 2026-12-04 05:54 CET.

The repository’s build-owner registry contained an entry for `variable-owner`, the Cargo fixture created by the Process command-configuration law under its issued runtime captures directory. Its manifest was gone and Git ignored its path. Of 5,217 registered manifests before the repair, the batched Git check returned exactly this one ignored manifest. Owner reconciliation left its row intact because missing ignored paths were exempt. Its Git-free manifest walk also omitted the cache policy’s existing `runtimeStateDirectories` exclusion.

The reconciler now uses that declared path boundary both when discovering manifests and when reconciling existing rows. It identifies runtime-state rows even if the ignored manifest has disappeared. The locked writer removed exactly `variable-owner`. The follow-up reconciliation returned no changes or findings and the authored Mesh model row remained registered.

The language-agnostic fixture reproduced the issue with a live scratch crate, an absent ignored crate, and an unregistered scratch crate. A real manifest at a sibling path sharing the same prefix remains discoverable. All 45 owner registry tests passed with 321 assertions, and the independent Python TOML and path-based oracle agreed.

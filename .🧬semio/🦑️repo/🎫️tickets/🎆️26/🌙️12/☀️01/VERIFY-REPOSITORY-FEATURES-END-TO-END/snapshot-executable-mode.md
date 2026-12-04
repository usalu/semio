# Snapshot Executable Mode

The failing hook was executable (0755). The snapshot's local copy fingerprint still used the older size/time/inode/link shape, while inventory and digest expect an executable marker before the link. The digest consequently interpreted the copied executable as non-executable and refused the snapshot.

The snapshot copy and fallback inventory now use the same executable-aware identity as native inventory. Copies retain source mode, stage into unique private paths, and publish only when size, inode, modification time, change time, mode and link target remain stable. This also fixes existing regressions for a concurrent equal-size rewrite, link replacement and a staging-name collision.

The added execute-mode fixture changes non-executable to executable and back; a Python SHA-256 oracle independently verifies each captured and refreshed digest. The new focused test failed before the fix and passed afterward. All four copy tests and all 34 snapshot tests passed; the limits check passed. The native inventory/digest tests were attempted but require SEMIO_TEST_SNAPSHOT_WORKER, which was absent in the light runner; they produced no native result. No hook permissions or Git state were changed.

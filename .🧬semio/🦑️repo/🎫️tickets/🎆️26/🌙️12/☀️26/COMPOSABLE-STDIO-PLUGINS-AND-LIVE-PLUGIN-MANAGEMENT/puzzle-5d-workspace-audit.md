# Puzzle 5D workspace ownership

The geometry-import package incorrectly named the Puzzle plugin root as its workspace and was omitted from the Puzzle 5D member list. Its explicit workspace now resolves to the 5D artifact root and its manifest is listed exactly once. The other 32 packages already resolved to that same root and were listed. SQLite/TOML check 20261229T185323804Z-31718-i14tfs verifies all 33 package workspace declarations and member counts.

Managed isolated offline lock generation 20261229T185311997Z-30682-b5rlbw completed with exit 0 after waiting for capacity, resolving 1,601 packages. Because generate-lockfile was requested, Cargo selected latest compatible versions available offline across the 5D lock; it is not asserted to preserve unrelated version resolutions. The resulting lock includes exactly one geometry-import package. No Hub or 2D lock was touched.

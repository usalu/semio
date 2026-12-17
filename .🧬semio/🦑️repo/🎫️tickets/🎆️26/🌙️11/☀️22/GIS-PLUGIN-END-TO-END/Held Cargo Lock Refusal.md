# Held Cargo Lock Refusal

The held callback compares the prepared lock's SHA-256 before and after the callback and emits `failed workspaces.cargo.prepared-lock-changed-during-held-callback` with an empty value map. Its missing English and German catalog entries masked the refusal. The exact typed refusal now maps to the existing cut retry while preserving its original cause; cancellation remains prior to retry and the lock fence remains unchanged.

The GIS3D log records `cargo:update` adding two packages and later several updates reporting zero additions, followed by preparation recipes and the fence failure. It does not record the sealed lock path, before/after hashes, exact callback boundaries, or the writer, so it cannot establish whether a recipe or concurrent process changed the observed lock. The update output alone is not proof of the cause.

Focused repo light test run `20261216T202542124Z-51991-e30j8n` passed all three retry tests and 13 assertions, including both translations, the actual workspace refusal, cancellation, and rejection of other error classes.

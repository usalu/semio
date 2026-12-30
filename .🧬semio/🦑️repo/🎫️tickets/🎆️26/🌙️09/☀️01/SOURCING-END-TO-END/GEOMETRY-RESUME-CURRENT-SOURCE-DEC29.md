# Resume current geometry source

The active `resumeGeometry` command looks up the current Sourcing object and calls `geometry_cache::resume`. Previously the cache resumed a stopped key solely because it was last associated with that object ID. If the row values or active definition changed before repaint, it could queue evaluation of the old source even though the command had received the new row.

Resume now compares each held coarse/fine key with the current active definition fingerprint and current stored values. It removes an obsolete hold through the existing per-instance settlement path, preserving another instance’s hold, and resumes only a matching key. If the definition is unavailable it removes obsolete holds; the normal repaint may request the current geometry when available. This fixes an active preview source transition and does not mount a Stock import action or assert funded geometry evaluation.

The existing domain-public test target now checks same-source resume, changed values before repaint, a missing definition, the newly requested key, and a second instance that retains its old work. Its six-case neutral fixture matched an independent lodash set/identity model. Rust execution is deferred to the coordinator’s queued native run; source census was requested.

# Dependency ownership progress cadence

The preservation ownership walk published a structured event every 64 operations, producing the observed terminal flood. The neighboring store-ownership walk already uses the authored 200 ms ownership-walk pacing policy. Preservation publication now uses that same policy, emits its first eligible count and flushes the latest count after the walk. The custody checkpoint still runs for every ownership callback; each original 64-operation batch still yields and rechecks custody. No storage algorithm or active process changed.

The exact production helper ran in a Node VM for the neutral fixture and produced counts 64, 192, final 256 while preserving four yields and ten checkpoints. An independent SQLite recursive oracle returned the same counts. The Bun regression and fixture were added but not run during CAD.

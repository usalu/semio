# Replication Facade Conflict Proposal

The server matched the held incoming digest at 21:33. Compared with the recorded base, the server adds three diagnostic exports and two of the four exports added locally. The proposal preserves all local additions and adds the three server exports at both facade levels. The current provider root names those three, but does not name two locally added key exports; their availability through other reexports and the whole crate still require Cargo verification. This patch is unapplied and the server and local hashes must be refreshed before use.

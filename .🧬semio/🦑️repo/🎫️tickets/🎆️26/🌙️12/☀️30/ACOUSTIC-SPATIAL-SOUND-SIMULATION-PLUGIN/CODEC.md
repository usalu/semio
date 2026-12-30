# Acoustic room codec source

The unregistered host module `📦️room-codec.rs` contains a revisioned scene snapshot, a revision-checked room mutation and an ordered diff. Snapshot text and pack parsing validate the scene and revision against the simulation domain. Mutation admission uses the domain journal's decision and replay functions. Diffs guard the whole prior snapshot, validate each target, and apply transactionally; inverse diffs restore prior snapshots in reverse order. Mutation undo is a new revision-checked `replaceScene` event.

The source follows Print's framework trait interfaces for Text, Pack, operation and diff serialization. The canonical snapshot envelope is `acoustic.room` and the extension is `acoustic`. The command's JSON member is `expectedRevision`. An authored test covers that key, stale changes, undo shape and snapshot Text/Pack round trips.

The source parses under rustc's AST parser, but it is not attached to the host, compiled against the framework, registered, or proven to satisfy all trait and macro bounds. It requires the host's Scene/change wire helpers to be visible to sibling modules and the framework dependencies listed to the coordinator. Cargo manifests, descriptors and transport remain outside this task. The pinned nightly did not have rustfmt installed.

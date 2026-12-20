# Repeated List Delta Duplicate

The 13:05 cut `30f052210373` and the live file again contained two `ListDeltaView` impls in the same native macro arm. Both had the same three associated types and 13 method signatures and bodies after normalizing the index parameter; their method order differed. Removed only the later duplicate, keeping the first and all other current source.

Read-only peer sample showed mixed convergence: g1-m02/m03/m13 had two, g1-m04/server had one with the exact repaired local hash `c9c3b61afe81`, g1-m07/m12 had one at other hashes, and g1-m06/m08/m20 had none. The advisory claim on this file was granted and remains held until the parent confirms the next source cut. `repo replica quarantine` scopes origin and time rather than one path and can change other files; it was not run. No nonintrusive path-scoped reconciliation was found and no daemon was modified.

Rust/WASI compile remains pending. The 13:05 host emitter cut is immutable and still contains the duplicate; only a later cut can include this repair.

Claim visibility is uncertain: `claim add` returned granted twice, but `claim list` returned no claims while its reader reported pending/stale state. The file still had one implementation at the last local check; no durable claim propagation is asserted.

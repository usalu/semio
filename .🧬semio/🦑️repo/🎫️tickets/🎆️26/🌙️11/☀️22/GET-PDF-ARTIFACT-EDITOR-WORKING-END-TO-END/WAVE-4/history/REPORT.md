# Transition dependencies: no patch, the full list is relied upon

Read in source, not run.

## Undo is not the cause
`undo_lane_position` and `redo_lane_position` (`🏪️store/⚙️engine/📥️lifted/🏪️store/↩️supersede-undo-redo-and-backbone-pump/🦀️.rs:209-226`) name the operations of the one selected edit, as payload and as dependencies. The mounted path (`🏪️store/🕰️history/🎮️command/🦀️.rs`, stages 5-6) collects the same: `forwards` of one edit. Its size does not depend on the number of earlier edits.

## The large record is a `Commit`
`checkpoint_transition_of` (`…/🧱️store-components/📥️lifted/🏪️store/📒️store-log-operations/🦀️.rs`) and the mounted `commit_dependency_source` set `dependencies` = the operations of every pending edit, plus the parent checkpoint's and the line's origin records.

## Who needs the list
**Causal delivery does.** `ingest_remote_merge` (`🏪️store/⚙️engine/🧳️bundle/🦀️.rs`) puts every remote record, transitions included, into `MutationDag::insert` (`📡️replication/🔗️causal/🦀️.rs`), which holds a record as pending until every id in `dependencies` is applied. The history fold reads the operations from the payload and refuses one it does not know (`fold/🦀️.rs:636`, "transition references unknown operation").

**Edits carry no dependencies on each other** (`Mutation::dependencies()` returns an empty list and I found no override; the one-item publication writes `Vec::new()`). So among the operations a `Commit` names there are no causal edges, and all of them are heads. Keeping only some of them would let a `Commit` overtake the others, in another tab, a merge or after the hub or `document_backbone_batches` split the records into several batches, and the fold would refuse the ingest.

Not reliant: `transition_retraction_closure` (hub refusal) starts from transition ids only, so operation ids never enter it; a persisted log is folded from the payload.

## If the size should still come down (not done)
`MutationDag` would have to treat the operations named by a history transition's payload as dependencies itself. `dependencies` could then hold only the two origin records, and the record would shrink by about half. This changes the gate in shared replication code (it would decode transition payloads), so it is a design decision for Note. It stays linear per check-in because the payload names every edit.

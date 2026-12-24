# 1223c actor death: overtaken presence publication

## Cause (by reading `~/.frz/bim`, not reproduced)

`publish_mounted_typed_operation_unit` sends an error of `advance_publish_one` of the presence, transient and window transient stores as `OriginalPublicationAdvanceFailure::Primary`. That is a turn failure (`original-turn.semantic`) and ends the actor. The durable lanes (artifact, config, draft, window config) return a domain failure, which only fails the operation.

Two operations admitted close together capture the same generation. The first commit overtakes the second:
- before its publication began: the newer value was dropped with `interactive-job.stale`;
- after it began: `InvariantViolated ... became stale before commit`, actor dead.

Same hazard: transient lane, window transient lane (also after a document replacement), and a store that started closing.

## Patch `1223d-presence-overtaken.patch`

- Before each step the unit asks the store to `withdraw_overtaken`. The publication closes without a fault; the closing retirement returns its preparation, base read and factory. No result page or receipt exists yet, so no reply is waiting.
- The mutation stays with the operation until its store published it (a clone goes into the publication). The next unit of the same operation begins again on the current generation. No further event is needed.
- Ephemeral lanes begin on the current generation instead of the one captured at admission.
- Presence and transient: a mutation is dropped only if a later operation already published a mutation of the same key, or the store is closing (`supersedes`, `record_published`). Another key writes other fields and is published afterwards on the new generation.
- Window transient: an emission captured on a replaced document is dropped (`replaced`).

Store behaviour of `advance_publish_one` is unchanged, so the existing retirement laws keep their expectations.

## Laws and limits

`an_overtaken_publication_is_withdrawn_and_the_last_position_wins` (store level) and `an_overtaken_publication_advances_through_the_unit_without_ending_the_actor` (A begins, B begins on the same generation and commits, A advances through the typed-operation unit; presence and transient, older and newer B).

Not covered: a store that is closing while a publication is in flight and the window transient lane. Not compiled. The mutation clones are not charged to the retained ledger.

A mutation states what it writes (`Mutation::overtaking_key`: leaf kind plus `overtaking_target`, default none); only an equal key overtakes. BIM claims target their workset, so claims of different worksets both survive. The store keeps 16 keys and forgets the oldest.

Window transient has no `supersedes` rule on purpose (review): the BIM window mutation is whole-state and a click publishes the durable lanes first, so a newer pointer move overtakes it; the rule would lose the click's gesture step, without it there is only a brief jump back.

Restarts are unbounded there: a slow operation starts again for as long as newer ones keep committing.

## BIM presence field mutations (in `~/.frz/bim` and live; only the claim target and its law are in the patch, because they need the framework method)

`BimPresenceMutation::Snapshot` is replaced by `Typed`, `LookedThrough`, `MovedToStorey`, `ClaimedWorkset`; the presence store uses `cold_transient_preparation_factory`, so each diff is computed against the presence that is current at publication. Laws in `👥️presence/🧪️tests/🔬️unit`. Script: scratch `host-surfaces/presence-fields/apply.py`.

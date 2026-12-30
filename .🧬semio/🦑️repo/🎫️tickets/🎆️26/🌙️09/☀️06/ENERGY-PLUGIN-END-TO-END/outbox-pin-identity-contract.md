# Outbox per-record pin identity: failing contract

No implementation patch is safe on the evidence available. The current record schema requires `pinned: boolean` and explicitly forbids additional properties; it stores no pin holder, generation, or blob-hash list. The live owner inspected for the earlier through follow-up used SHA-256 `c73231af271ef1ec2a7e8a967d774a31c33d3d025e6da2635e714e8c9161a33`. The user requires preserving current persisted state, while repository instructions prohibit compatibility layers and migration scripts. A new per-record holder field cannot safely be assumed present on existing rows. The state transition and authority for already pinned rows must be decided by the outbox/blob owners first.

## Actual red tests

`outbox-pin-identity.test.ts` uses the real durable owner and its existing IndexedDB double, plus a controlled holder-set blob double. Its language-neutral `outbox-pin-identity.fixture.json` records expected outcomes. Managed Bun run `20261230T043911895Z-86454-268vfi` produced three expected failures and two passing controls:

- An old row's delayed post-commit acknowledgement removes a replacement's pin because both generations use the same holder.
- Distinct scopes whose slash-separated fields serialize identically share a holder; deleting one unpins the other's retained row.
- A second writer pins a different blob before noticing that the scoped ID is already stored, then skips the duplicate without releasing the unused pin.
- Adoption followed by removal and retry of a failed pending pin pass under the current implementation; a repair must preserve both.

The post-commit race is also asserted as an observed counterexample in `outbox-discard-races.test.ts`. The double controls the race but is not a native browser IndexedDB or actual blob store test. `outbox-pin-identity-sqlite.mjs` independently models deleting only an old generation and cleaning an unadmitted generation; it passed. It models identities supplied to it and does not prove a generator is collision-free.

## Proposed record law and boundaries

`outbox-pin-custody.schema.json` is a detached schema fragment, not a compatible replacement for the existing record. A committed record has either no pin or one explicit immutable holder identity for its original blob set. Each new admission receives a unique holder distinct from every still-reachable prior admission, including same scope/id and identifiers containing separators; the identity is established before `pin` and carried through every retry of that exact pending admission. Do not derive it solely from scope/id or assert mathematical uniqueness from a random UUID without an owner-defined uniqueness authority. The outbox and blob-store lifetime/reset boundary must keep identities disjoint while old holders may remain.

The sequence is reserve unique admission identity, pin under it, atomically decide duplicate-or-insert in the outbox transaction, and commit its exact holder with the accepted row. If another row wins the duplicate race, release only the rejected admission's holder, never the existing row's. Overwriting or removing a queued edit while its pin is in flight must settle that exact attempt; no stale completion may publish or lose its cleanup. Pin failure, outbox abort and retry keep or retire the correct pending admission without generating untracked holders. Adoption changes the writer field but retains the row holder unchanged. Removal and bounded discard collect the actual holder from each selected committed record in the deleting transaction and acknowledge those exact holders only after commit; a replacement generation remains independent.

A practical atomic reservation cannot be hand-waved: pinning is in the blob database and insertion is in the outbox database. If the process crashes after pin but before row commit, an in-memory token alone leaves an orphan. Persisted admission/cleanup custody and idempotent retry are separate owner protocols, as are the already documented explicit-revert quiescence and post-commit release intent. This task does not prescribe or implement those protocols.

## Persisted-state blocker

Old rows have only `pinned: true`, and the old holder `user/document/id` is ambiguous. With two scope triples that serialize to the same holder, the blob store's holder index identifies the union of blobs and the old rows do not say which blob belongs to which row. Releasing or splitting that holder based only on the present schema can lose another row's pin or assign it incorrectly. A safe owner must establish authoritative old-row blob association, keep ambiguous pins conservatively until safe, or choose an explicitly authorized clean-state boundary; this task has not established any of those. Do not invent a silent wipe, compatibility shim or migration script.

After owners specify persisted-state handling and reservation/recovery, port the detached regressions to the owning suite and turn them green, then test pin failure before and after actual pin commit, duplicate insertion races from multiple tabs, queued edit replacement, aborted outbox transaction, adoption, close/reopen, cancellation, release failure/restart, and holder isolation across database reset. Validate the whole record schema in each implementation. No live product source was changed.

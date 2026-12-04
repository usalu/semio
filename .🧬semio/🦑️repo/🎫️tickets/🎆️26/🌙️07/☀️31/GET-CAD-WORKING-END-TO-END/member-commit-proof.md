# Member Commit Proof Boundary

Static inspection and a bounded comparison primitive; no compiler or runtime test was run for this revision.

The actual Store ingest first inserts into a cloned causal DAG. The DAG can mark an identity applied even while its transition remains in `pending_reprojection`; only later adoption places the transition into committed history. The existing transition duplicate check scans committed transitions and compares ID, forward schema and payload synchronously. The operation-edit duplicate check reconstructs encoded envelopes and allocates. Neither provides an effect-backed, bounded proof tied to the exact Store and original retained row, and `AlreadyApplied` from the DAG is therefore not an acknowledgement witness.

`RetainedMutationPayloadComparison` now borrows the exact incoming and established envelope owners and a caller-supplied target-document string for its whole lifetime. It compares incoming document to that target, then mutation ID, forward schema and canonical forward payload. Each funded turn inspects at most 64 contiguous text bytes or one paged payload byte. Paged turns quote both radix reads, return their actual recorded work and do not allocate; denied metadata or work grants leave the cursor unchanged. Its Boolean result establishes only the borrowed comparison: the target string must come from the authoritative Store, the established row must come from committed history, and the two owner borrows must be held under genuine leases. It is not a Store-issued commit witness and does not permit a member acknowledgement.

The neutral JSON fixture covers equal rows and document, ID, schema and payload mismatches, including a multi-page payload. Its test independently compares fixture outcomes using the existing third-party SHA-256 library. The test is unexecuted. `repo limits` reported zero over and one near: the causal test crate has 3451 of 4000 active lines. The running Flow build compiled the causal crate before this source change and does not verify it.

A complete issuer-bound acknowledgement still needs a Store-owned, cancellable history lookup holding the exact target Store and committed entry under its original retained read lease; a bounded DAG observation that distinguishes pending from applied; an authoritative committed-history publication check for pending reprojection and provisional group visibility; and a receipt tied to the exact retained member row and Store issuance. Ordinary edits additionally need bounded canonical envelope reconstruction or an equivalent retained operation payload witness. Neither the old whole-batch ingest nor the authored atomic gate is an acceptable shortcut.


## Store-Bound Transition Comparison

The Store log now offers a grant- and fuel-admitted lookup of one `ArtifactHistoryKey` in its actual transition ledger. `get_key` checks the slot generation and excludes uncommitted group visibility. A successful lookup lends the established transition and the Store’s real document ID, together with the caller’s incoming row, to `RetainedMutationPayloadComparison`. The cursor’s Rust borrows hold the exact Store and incoming row immutable for the comparison lifetime. The `ArtifactStore` delegate exposes this single staged action; missing, stale or not-yet-committed keys fail closed. It does not assert DAG application, reconstruct ordinary edits, establish an application acknowledgement, or enable inbound routing.

The adjacent neutral fixture law covers denied grant, stale key, committed equivalent row, wrong document and conflicting schema. Scoped `repo limits` passed over 29 files and three compile units. No compiler or runtime test has run for this revision. An actual reusable acknowledgement still requires a genuine Store-issued receipt tied to the retained member row, scheduler-safe owned read leases for comparisons across turns, pending-dependency handling, and ordinary-edit canonical reconstruction. The direct borrowed comparator cannot be retained self-referentially inside the Store across scheduler turns.


## Store-Bound Causal Observation

`RetainedDagObservation` borrows the exact DAG and incoming mutation identity and inspects at most one applied or pending identity per grant. It reports `CausallyApplied`, `Pending`, or `Absent`; causal application does not assert durable Store commitment. It refuses to start while the DAG has an active original seed transaction, checks its bounded identifier limit, and holds the DAG immutable for its whole borrow. StoreLog and ArtifactStore expose a funded birth against their own DAG after checking the incoming document against that Store’s actual document ID. A wrong document fails closed.

The neutral fixture law exercises applied, dependency-pending and absent identities, denial and wrong-document refusal against a real Store. It has not been compiled or run. Scoped `repo limits` reported zero over and one near: the causal test crate has 3480/4000 active lines. The cursor is borrowed, so an owned scheduler-spanning history/DAG source or another explicit lease remains necessary; no receiver, application, acknowledgement, Hub or network route was enabled.

## Native causal laws passed

The admitted warm Cargo invocation built and ran the two exact retained-batch tests after 1,304 seconds of capacity wait. Both passed. The same executable then ran seven exact laws covering the source-bound decoder, cancellation, terminal extent, canonical paged fields, paid retirement, and the neutral SHA-256 payload-comparison fixture. All seven passed in 0.03 seconds. Its SHA-256 was unchanged across execution. The original build and named results are in 🗑️generated/link-retained-causal-batch-after-flow.log and 🗑️generated/native-retained-causal-batch-warm-law-set.log. This is native evidence for the causal crate and payload comparator. The Store and Hub integration were outside this test executable.


## Retained Transition Key Candidate Search

`RetainedTransitionKeySearch` borrows the exact incoming row for its lifetime but owns an `ArtifactHistoryReverseCursor`, so it does not retain a self-reference to the child Store. Its funded birth binds the Store transition ledger issuance, backing authority, and Store generation. Each funded step checks that identity and target document, then asks the existing retained cursor for at most one committed-visible transition and compares the bounded mutation ID without cloning history. The cursor itself checks ledger source, visible length, tail and revision across steps. A candidate key is not a commit or payload receipt; it must immediately pass the Store-bound canonical comparator before any acknowledgement. Exhaustion reports only that this traversal finished without a candidate, not an irrevocable absence claim.

The neutral fixture law covers denied grants, wrong Store authority, changed generation, equivalent candidate, same-ID schema conflict and missing ID. The test has not been compiled or run. Scoped `repo limits` passed over 29 files and three compile units. Direct mutable StoreLog/ledger APIs remain publicly available, so the caller must use the authentic Store-owned protocol and revalidate the candidate; generation alone is not a proof against arbitrary in-place external edits. The normal receive route, owned row lease, committed acknowledgement, and Hub path remain open.


## Ready-Row Verification Law

A test-only Store protocol now starts with an actual member message in the parent StoreWire inbox, admits and advances its retained decoder under effects, and borrows the resulting ready row. It drives that same row through the child Store’s retained transition-key search, Store-bound canonical comparator and causal identity observer. It checks the neutral fixture’s equivalent candidate, preserves the original front identity and later queued row, verifies that the legacy drain remains gated, then cancels with the row retained and invokes paid Store close. This test does not authenticate a composition lane, apply a child mutation, issue an acknowledgement, or enable a normal receive route.

Scoped `repo limits` passed over ten files and one compile unit. This law and its underlying recent seams have no compiler or runtime verdict in this revision; no build was started.


## Effect-Bound Ready-Row Loan

StoreWire now exposes one funded ready-row loan that borrows the active member row, its exact queued owner/slot/child lane, the original front identity and the remaining `RetainedAllocationEffect` together. The loan is tied to both StoreWire and effect lifetimes; it has no row transfer or acknowledgement. It checks the original front before admission and returns no loan after decoder cancellation. Its `parts()` method lends the actual row and remaining effect for bounded work in that same turn. This establishes no authorization of the lane or child, and does not produce a durable commit receipt.

The existing neutral Store protocol law now also covers denied item and work grants, a swapped front, unchanged row identity, the lane fields, cancellation, and paid close. Scoped `repo limits` passed over 37 files and three compile units. No compiler or runtime test has run for this revision; the coordinator’s in-progress Cargo invocation uses an earlier immutable snapshot. The normal route, scheduler-spanning owned verifier, child apply and acknowledgement remain open.

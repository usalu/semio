# Member WAL replay law

The existing semio.member-wal.v1 envelope is structural: its checkpoint, eleven identity fields, opaque payload and payload extent contain no registration operation or registry sequence. MemberCommitOwner can append it under a held capability but presently has no production issuer. The existing generic durable group recovery explicitly refuses member WAL records. Engine lifecycle and ledger tail both currently interpret every Event as a Map decision.

A registration-capable WAL replay owner needs a distinct closed registration/retirement record and a trusted issuer binding to the same parent WAL. Replay must process transaction order, verify parent and exact member edge, reconstruct only live registrations, then admit a member event only against that reconstructed edge and its original parent checkpoint; retirement revokes the edge before later transactions. Unsupported or malformed records fail closed. Event decoding alone is not capability issuance. A member payload remains opaque until its own registered content owner validates it. Existing Map event behavior is unchanged.

Required neutral vectors: valid register → member; member without register; foreign space, parent, owner, slot, child, artifact, kind, dialect; retired registration followed by member; register → retire → new registration with distinct sequence; duplicate registration and out-of-order sequence; malformed or unknown tags; parent checkpoint mismatch; Map decision mixed with member records; close and reopen after forced Fsync; exact replay and interrupted or torn tail. These are acceptance requirements pending a schema and production registration issuer; no admission may be inferred from member data.

## Fail-closed dispatch foundation

The existing bounded member WAL discriminator/structural reader is now exposed by the artifact contract and shared by engine open, ledger tail and durable group recovery. For a recognized and valid member event, both read paths return the existing explicit unavailable refusal; malformed member data remains corruption, and all nonmember events retain canonical Map-decision validation. This is classification only: it installs no membership, consumes no client-granted authority and does not enable the socket gate.

The existing real member-fence fixture now verifies both ledger-tail and engine reopen after the forced-Fsync event refuse an unregistered member with the neutral declared reason. Package semio-os-kernel-db-artifact-engine, filter held_parent_snapshot_refuses_stale_and_fsyncs_one_equal_member_record. Rust 2021 parser passed 20261213T083924913Z-9840-2vzq8h and 20261213T084012291Z-10560-i1j3v0; Node validated neutral fixture 20261213T084012270Z-10561-2atrwo. No Rust execution was admitted.

Positive replay is deliberately pending the independently owned authenticated registration/retirement schema and server issuer, exact sequence and a member payload application owner. Native-lock confirmed that no such tag or issuer exists yet.

## Standalone registration candidate, not group decision

The engine now recognizes the separately tagged registration candidate using a bounded 4096-byte stack frame, explicit WAL cursor grants and the shared canonical structural decoder. The engine opener and ledger tail both refuse a valid standalone candidate as unavailable; malformed recognized candidates are corrupt, while unknown data continues to the existing Map validator. This reader cannot issue, authorize or activate an edge. A new test consumes the registration neutral wire for valid, truncated and unknown cases, and another writes a raw untrusted candidate with Fsync and asserts ledger and reopen refusal. The raw write is a test of recovery, not a production grant. Parser passed 20261213T085618365Z-19748-vvrpu1; Rust tests are not run.

A registration frame must remain pending: Layout parent edge and child genesis require the same durable decision or a separately verified committed parent event. The verified post-apply edge must include the exact page entry ID, and the admission binds the live parent authority generation. Native-lock owns that new contract and issuer. No positive group replay or socket enablement is claimed.

## Exact existing Map decision transaction boundary

Before a new member group can safely share this WAL, ledger tail must agree with engine reopen on the existing durable Map decision. Reopen requires one sole transaction body and the exact database document; ledger tail previously overwrote repeated Event decisions and did not verify the decision document. Ledger tail now counts all committed body records and validates both properties before advancing the checkpoint. Standalone registration and member-event refusal are unchanged.

A shared neutral fixture covers exact, foreign-document, duplicate Event, Event plus outbox, and Event plus command. SQLite independently validated all five (`20261213T101211951Z-82268-jidd4s`); Rust 2021 parser passed (`20261213T101138363Z-82020-3wicjn`). The Rust fixture calls the same production boundary function, but has not been compiled or run; no Fsync/reopen execution or positive member replay is claimed. The actual atomic parent-edge/child-genesis decision owner, canonical settled wire and authenticated issuer remain missing, so the member gate remains closed.

## Candidate group identity law and missing durable authority

`AtomicWalEdit` is the existing SAE1 descriptor for one document’s original media group. It records an edit ID and count, and admits rows only when their `document_id`, actor and complete `TransactionRef { id, tool }` agree. `AtomicSocketEdit` also binds every fragment to the same authenticated document and actor. These invariants cannot be repurposed as a cross-document registration: the verified edit holds only same-document envelopes, not a server-minted child genesis or a held parent/child decision. The separate `MemberGenesisGroupRef` preflight joins a candidate registration and parent/child body hashes, but has no committed wire tag, full original transaction identity, verified payload bytes or durable owner. The distinct member registration frame remains a candidate and cannot activate replay.

The actual missing adapter boundary is the object-safe Hub `DocumentOpenCatalogAuthorityV1` over the authenticated complete-group owner and held `MemberQueryFrontierGuard`, joining the verified signed child selection, server-allocated child identity and checked genesis to the same parent proposal and full transaction, then retaining the exact decision and payloads until the one atomic fsync and paid retirement. No such input owner, canonical decision encoding or settled replay owner currently exists; a raw record or matching client fields cannot supply it. Preserve SAE1 and fail closed until this owner and format are actually defined.

`member-decision-owner-law.json` and `member-decision-owner-law.mjs` provide an executable SQLite-backed candidate join specification, not wire bytes or a capability issuer. It models exact parent and child DB-document binding, one parent and one child-genesis role, actor and both transaction fields, a held Source and a committed decision; nine positive/foreign/duplicate/uncommitted cases passed `20261213T102853907Z-95078-70lhd7`. The booleans stand for future owner proofs, not evidence that such proofs exist. It deliberately does not define a serialization, assert a public-to-DB mapping, or activate any production route.


## Settled decision semantic law

The schema-first ticket-only `MEMBER-SETTLED-LAW.schema.json`, `.json` and `.mjs` model the desired ordered checkpoint, checked parent edge, server child genesis, single decision, append, Fsync and replay. The model joins parent and child documents, actor, complete transaction id and tool, checkpoint and page identity, and independently hashes neutral bodies. Ajv and SQLite passed 19 positive and negative cases (`20261213T115958398Z-51843-opqp8t`), including uncertain append and replay mismatch. SQLite here is an independent logical join oracle, not the actual WAL or a crash/reopen proof. The issued and decision markers represent missing owner evidence, not proof or capabilities.

`MemberGenesisGroupRef` remains unused by a production owner and checks only structural values and claimed body hashes. The current Store fixed-three `append_durable_group_decision` owns the bounded preflight, exact single Event and Fsync boundary and treats submit errors as uncertain, but its typed record and recovery are specialized; a child-group decision cannot be routed through it without a new authenticated typed owner and compatible replay. This law adds no production wire tag or authorization.

The law was then strengthened to check the entire phase trace, including Fsync before append, missing Fsync and missing replay; 22 cases passed Ajv and SQLite (`20261213T120034937Z-52469-zucqgy`).


## Existing retained one-event submission owner

`🛢️db/🗿️artifact/⚙️engine/🔒️member-commit/🦀️.rs::MemberCommitOwner` already retains one bounded WAL batch across a held checkpoint check, preflight, Fsync and paid close. It enters `Uncertain` immediately before submit, returns a committed `(transaction_id, segment_index)` only on the Fsync receipt, and refuses retry once submission is uncertain. Its capability constructor is test-only and its input is a standalone member event; neither can authorize a parent/child decision. The separate Map group append additionally owns exact fixed-three document/anchor validation, durable decision dedupe, frontier mutation and Store receipt; its submit or subsequent retirement errors are uncertain.

A possible common crate-private primitive is a retained single-Event batch and submission phase, receiving a separately authenticated typed decision owner and returning the exact WAL receipt without interpreting its bytes or advancing any document frontier. Both current paths must retain their own admission and post-commit semantics, and a real uncertain outcome must be reconciled by committed WAL replay rather than assumed absent. This is a proposed extraction, not an installed carrier or issuer.

The existing private `held_parent_snapshot_refuses_stale_and_fsyncs_one_equal_member_record` fixture now joins its committed receipt to the exact replay transaction and segment and compares all replayed event bytes, on top of the original one-record, stale/cancel and unregistered-reopen checks. Rust 2021 parser passed `20261213T120333442Z-54800-nuzalg`; Cargo execution remains unrun.

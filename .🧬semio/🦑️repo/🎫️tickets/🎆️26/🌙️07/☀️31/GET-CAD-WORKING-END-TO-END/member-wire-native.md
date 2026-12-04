# Native Member Wire Findings

The existing schema already assigns `Member` ordinal 3. Its three lane fields are `String` and its `envelopes` field is contiguous `Vec<u8>`; `Mutations` uses `OriginalBackboneMessageBytes`, a `PagedBytes` owner. The outbox holds the latter and `transfer_to_channel_step` unconditionally wraps the donated owner in `Mutations`, so directing that queue handoff at a parent would misroute the child journal. A member delivery needs paid per-message owner, slot and child strings, an admitted queue reservation, and exact source binding across pending turns, then a `Member` wrapper holding the same original page owner.

The receiver is `ChildComposition::fold_member_inbound`, which drains the Store member inbox and calls `ReferenceSpaceMember::ingest_remote_payload(&[u8])`. That trait and its macro and double implementations must all accept paged original input. The causal `decode_envelopes` accepts `ByteReadSource` and reads pages directly, but constructs the entire decoded batch synchronously; it is not an incremental, budgeted decoder. A correct bounded consumer needs a retained causal decode owner with turn-based work and retirement, plus an inbox owner that retains pending messages while that decode and child application run. Replacing only the message field or gathering it into a vector would not satisfy that lifecycle.

The actor paths reject Member today, and the parent transport has no associated lane identity in the original child outbox. The local memory milestone therefore also needs a source-bound handoff from the finalize driver through the parent composition, and cancellation must close lane metadata, queued paged messages and the exact outbox under their original receipts. The existing member law is `a_member_finalize_reaches_the_other_replica_on_the_member_lane` in Flow node graph edit tests; it should be extended with small grants, queue contention, denied admission and cancellation before claiming bounded delivery.

The investigation isolated the required lifecycle from the root agent’s simultaneous changes to member trait and macro definitions. No build was started.

## Retained Causal Cursor Slice

The replication causal codec now has an experimental source-bound field cursor. It checks canonical counts, lengths, minimal varints, optional flags and terminal extent one step at a time; it retains each pending field until it hands the original range to `RetainedWireFieldDecode` or `RetainedWireBytesDecode`. It exposes and retains per-step receipts and rejects a different `PagedBytes` source. The adjacent test drives both recipient types from the existing language-neutral causal hex fixture and compares mutation IDs and envelope count with the existing cold decoder. A malformed trailing-byte case covers denial and cancellation.

This slice does not yet assemble typed envelopes, retire partial envelope recipients, drive the member inbox, or prove end-to-end replay. `repo limits` passed. The cursor and tests passed Rust parse-only checks, and `repo limits` passed. The initial facade test offloaded to g1-m03 but was cancelled because it would not run the causal crate’s nested unit tests. The correct causal crate test and separate actor test both fell back locally after remote capacity delays and were canceled to protect the product build; neither produced a verdict. The native local compile remains active.

`ActorId::admit_owned_text` now delegates to the existing fallible `SharedUtf8::admit`, moving an already-owned String under its shared header grant. It retains the original buffer if admission fails and accepts empty input like the wire decoder. Its separate test covers ownership, denied capacity, receipts and closure; that test has not yet run. This supplies one prerequisite for a typed envelope recipient; it does not assemble or ingest one.

## Recipient Work Remaining

The typed recipient must keep the cursor and the active field decoder until the matching grant receipt is collected. Text fields enter their designated owned slots; payload fields enter `CausalPayload` page owners; the actor text passes through `ActorId::admit_owned_text`. Dependency and target counts must be admitted before reserving their exact vector backing, and each decoded item moves only into an admitted slot. The final row is publishable only after its flag-selected fields are present and the cursor emits `EndEnvelope`; terminal batch success still requires the separate trailing-extent step.

On rejection or cancellation, an owning recipient must close the active field decoder, partial strings and vectors, shared actor and payload pages under the same retained-work/retirement authority. `MutationEnvelope` and its wrapper types already have `RetireOwned` implementations through `artifact_retire_struct!` and the identifier retirement module. A partial record can therefore retain actual `MutationId` values and reuse derived typed retirement; completed envelopes can use controlled retirement as well. The original source and any active field decoder still need their own retirement authority. The member inbox must then retain that recipient and its exact message source across turns rather than calling the present synchronous `ingest_remote_payload`.

## Typed Recipient Slice

`RetainedCausalEnvelopeRecipient` now owns one partial row, accepts typed scalar, text and paged payload fields under grants, retains partially reserved dependency and target vectors, moves the original actor text into its shared owner, and transfers a complete `MutationEnvelope` after validating required fields, counts and flags. The partial recipient derives `RetireOwned`; the existing envelope and constituent wrappers already implement typed retirement. The fixture test drives complete fixture rows and exercises controlled retirement of a partially received row and complete results. Rust parse-only and `repo limits` checks pass. No typecheck or runtime test has completed, and the fixture test and new recipient postdate the canceled test snapshots.

The full batch driver still must keep the original message and active field decoder bound to this recipient, admit real work and allocation effects before each step, handle error and cancellation closure, validate the terminal batch extent, and wire it to the composed member inbox.


## Native paged member transport and replay producer

The ordinal-3 member message now owns the same paged byte representation used by original root mutation messages. The Store inbox and reference member projection read those pages directly and the backbone owner retires the pages and lane text as distinct paid owners. The queue donor moves its existing paged backing and the admitted lane together. A neutral fixture covers both memory and channel queues, exact lane tags, original buffer pointers, denied grants, and paid disposal.

The original replay producer now selects a connected parent MemoryBackbone and yields while it admits the lane and donates the retained original history payload. The lane uses the registered owner's canonical path and exact slot/child key. Its metadata follows the time-travel member's controlled retirement if the session closes before donation. Port and actor-backed shared Hub transport still require their own proven lane protocol and do not enter this native MemoryBackbone route.

The current native `cargo check --lib -p semio-plugin-time-travel-turns` passed in 7m27s. That checks the production native producer and paged message types. The dedicated donor and ownership unit tests did not reach a verdict on the fleet and their local fallbacks were stopped to keep the CAD component build moving. The Flow two-replica law and batch-level retained inbox driver remain open.

[Memory sender audit](routed-history-sender-audit.md) · [Hub authorization boundary](hub-member-lane.md) · [Worker route audit](composed-replay-causal-delivery.md)

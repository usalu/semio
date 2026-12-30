# Replay frame admission boundary

The existing atomic inbox hot-frame header parser is now factored as `atomic_transport::parse_mutation_hot`. It verifies the exact canonical mutation wrapper, minimal bounded length encoding, exact body extent, and hot-message byte cap. Other frame variants including retract and member are refused. The existing atomic path calls the same parser then `AtomicBackbonePart::parse`; this does not change atomic group meaning. Neutral `replay-frame.schema.json` and `replay-frame.json` describe positive and hostile inputs, and Ajv validates the corpus. The unrun Rust unit selector is `semio_os_store_backbone::atomic_transport::inbox::replay_frame_tests::original_hot_mutation_frame_requires_exact_canonical_extent`.

This is framing only, not a coverage or semantic acceptance result. The ordinary retained batch receiver is `RetainedCausalBatchReceiver`; it supplies paid bounded field decoding and exact borrowed source identity, but the eventual owner must retain all rows until the entire batch has validated and bind each to the requested document/schema. The atomic owner `AtomicBackboneSections` admits all original parts with funded receipts and `AtomicBackboneDigest` authenticates a complete group before yielding `VerifiedAtomicBackbone`. That view now also implements `RetainedWireByteSource` over its original sealed sections; its schema and borrowed-byte identity unit law are authored but not compiled or run. the existing `decode_verified_atomic_backbone_at_document` synchronously allocates and validates the whole group after digest, so it is not a suitable paid replay proof. A bounded retained-source adapter and incremental prepared header, operation and group consistency verification are required before yielding exact group envelopes. No incomplete group, unsupported route, failed source validation or bare digest may count as covered. Store candidate comparison also currently refuses grouped metadata and member ownership.

No native build, test, or download was run. The full requested coverage admission remains incomplete and the renderer must retain all such replays.


## Paid ordinary admission follow-up

The ordinary receiver exposes each row as soon as its end token is reached. The batch cursor checks the exact trailing boundary only in phase 24, after its final row has been taken. A replay coverage owner must retain all rows, with paid page reservation and controlled retirement on rejection or cancellation, and expose none until that phase succeeds. A positive row-by-row coverage result before then can accept a malformed suffix.

The existing cursor hardcodes the default aggregate dependency and target limits and the fixed identifier, schema, payload and envelope ceilings; it does not accept a captured DocumentBackboneBatchLimitsV1. The synchronous exact decoder accepts configured limits and validates them against its ceiling. A correct paid owner must capture and validate the same limit object at admission and thread it into the cursor, including the operation payload ceiling; otherwise it can silently use a different local policy. The paid receiver alone is not a complete equivalent of the synchronous exact decoder.

The existing funded collection pattern is PagedList reserve_capacity_one_funded followed by adopt_reserved; allocation failures retain a receipt and require controlled retirement. MemberInbound is a useful receiver/effect model but intentionally loans a row before completion and therefore is not itself a replay proof. Atomic prepared-header and whole-group semantic binding remain separate missing phases. No ordinary coverage owner or positive durable result was added in this follow-up, and no Rust build was run.


## Configured retained cursor prerequisite

`RetainedCausalCursor::with_limits(source, limits)` and `RetainedCausalBatchReceiver::with_limits(source, limits)` now capture the complete `DocumentBackboneBatchLimitsV1` within the ordinary default ceiling; existing `new(source)` keeps its default behavior. The cursor applies configured batch bytes, row count, per-row and total dependencies and target segments, identifier bytes, schema bytes, and total payload bytes while preserving source binding and terminal trailing-byte validation. The neutral cases and schema are beside the retained causal implementation; the Rust parity test compares them with the existing exact configured decoder. Ajv validated the fixture. The Rust test has not been compiled or run. This does not provide whole-batch retained ownership or a replay coverage receipt.


## Single-row ordinary admission

`replay_ordinary::ReplayOrdinaryAdmission` borrows the exact original frame and document, captures configured limits, retains one decoded row until complete terminal extent and document binding, and exposes it by shared reference for a downstream probe. It refuses multirow, empty, unsupported and recognized atomic frames and atomic tool metadata. The row loan is admission, not archive coverage. The loan must outlive the downstream probe and its funded closure. Cancellation is funded and `retire` transfers the owned core to controlled retirement. Neutral cases passed Ajv; Rust tests were not compiled or run. The current atomic fixture is an unsupported malformed frame, not a constructed valid atomic frame.


## Reborrowable original frame

The ordinary owner now captures the entire `OriginalWireSourceIdentity`, requiring its authority field, and a bounded inline document identity. Admission, each receiver turn and every funded row loan reborrow the same trusted original source; same bytes with a different authority are refused. The enclosing job must retain the immutable issuer and reborrow it through all turns. The real atomic refusal test now constructs a canonical sender frame, seals its part, and validates the group with the existing atomic decoder before giving that physical frame to ordinary admission. Ordinary, frame and verified-source schema vectors passed Ajv; Rust tests remain uncompiled. A prepared-header fixture is staged but no whole-group parser was implemented in this pivot.


## Owned replay source custody

The small replay source privately owns the existing job payload builder and its original ledger; a sealed payload receives a checked, process-local non-reusable issuance. Page lookup work is charged according to the number of job pages. The existing generic builder is capped at 256 pages and 4 MiB. Its new native lifecycle test constructs two real ledger-backed payloads and checks distinct issuances and controlled close.

A separate large replay source retains up to exactly 64 MiB in existing funded `CausalPayload` paged trees without changing generic job budgets. It reserves backing and copies bounded prefixes under the original effect, seals only the exact expected extent, supplies stable issued source views, and transfers the same tree into controlled retirement. Indexed reads and byte placement are conservatively charged 64 work units per byte, above the bounded page-path work at this extent. The source must be held at a stable boxed address and kept immutable while its view is in use. The neutral schema passed Ajv; native tests were added but not compiled or run. The boundary test checks the 64 MiB limit without allocating the complete maximum. No replay coverage receipt is established by either source.

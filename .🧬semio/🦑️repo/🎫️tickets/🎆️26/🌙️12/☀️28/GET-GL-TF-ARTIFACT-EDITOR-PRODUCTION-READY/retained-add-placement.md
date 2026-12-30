# Retained Add: aligned placement

The existing composite binary writer and the test-mounted retained placement owner now share `binary_placement`. It computes the exact four-byte alignment offset and resulting physical staged length for each view, including padding. It preserves the existing data-size admission order, including the case where admitted padding makes the resulting physical size exceed the nominal limit; overflow is refused. The owned cursor charges a fixed frame before committing each successive placement, binds the original Source and target parameters, and supports cancellation and paid close. It is not yet attached to page or mutation custody and does not enable Add.

The neutral fixture covers sequential misalignment, already aligned and near-limit padding. Independent Node Buffer materialization with AJV fixture validation passed all three scenarios. The authored `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/✏️editor/🎞️retained-import/placement-tests.rs` law covers exact/one-short retained grants, unchanged position after denial, and changed target refusal. Four Rust files parsed, but no Rust compilation or test ran. The advisory mutation WASI closure is 2,636/4,000 active lines.

Still required: bind the placement length to the actual staged-page owner, paid padding/page append, mutation encoding and one-shot output transfer, multi-view custody, and the remaining Add validation and meshopt path. This scalar step must not be used as evidence that the physical output was constructed.

## Owned stored-view placement

The private `StoredViewStage` now funds a one-shot placement receipt from its own actual staged page length and keeps the original Source and pages private. The receipt binds the proposed destination start and limit, and repeated calls cannot change either. The existing handoff law now authors exact and one-short placement grants, validates the 16,990-byte pages as offset 4 and physical staged length 16,991 for a destination start of 3, and checks changed-target refusal. Placement state retires before pages and Source.

The independent Node Buffer oracle materializes the same padding and confirms the 16,991-byte staged extent and original SHA-256; three modified Rust files parse. The Rust law remains uncompiled and unrun. The receipt is only a typed physical-layout plan: its proposed target has not yet been authenticated against the actual destination buffer, and padding/data have not been appended or converted to mutations. No live gate changed.

## Destination authentication

The stage now privately admits the destination snapshot under the same Source and drives the shared paid `BinaryDestination` cursor before placement. Its typed receipt includes the actual elected buffer ordinal, create flag and layout; start is taken from the first exactly resident declared buffer (or zero for a genuinely empty destination). The fixture law uses a short first buffer and a fully resident second buffer, requiring ordinal 1 and start 3, then checks exact and one-short placement grants. The stage closes placement, election, pages and both snapshot owners in reverse. No additional source clone or live mount was added.

The Node Buffer fixture oracle still confirms the physical extent and hash, and the two changed Rust files parse. The authored Rust integration law remains uncompiled/unrun; it does not yet append bytes or emit mutations. The size limit is still an explicit planner input.

## Private aligned physical staging

After destination election and placement, the test-only stage can now fund a provisional `PackageMemberBytes`, place zero padding and copy only the admitted original view pages into an independently owned paged physical input. The copy quotes original page traversal and bounded same-leaf append work, reserves pages separately, and hands the finished pages to controlled custody. Its reverse close retires physical output and provisional writer before the input pages and both snapshot owners. No user-facing gate changed.

The authored `view-copy-tests.rs::one_shot_handoff_keeps_source_and_pages_original` now checks one-short/exact writer birth, denied copying, padding and every staged output byte. The independent AJV/Node Buffer oracle confirms 16,990 original bytes, their SHA-256, offset 4 and 16,991 physical staged bytes; two Rust files parse. This Rust law has not been compiled or run. Mutation payload construction, multi-view output custody, and meshopt remain outstanding.

## Typed buffer-view draft

After physical pages finish, the private stage can now fund an allocation-free `ViewMutationInput` containing a typed `GltfBufferView`, destination insertion position and restoring flag. It derives buffer ordinal and aligned offset from the authenticated placement, insertion position from the privately owned destination, and length/stride/target from the original source view. It checks both original and physical extents and never mutates the destination. Views with a name, extras or extensions return `Metadata` for a future bounded metadata owner rather than dropping fields. The draft is not yet a `GltfCreateBufferViewPayload`, event, buffer-byte mutation or published mutation.

The authored existing `view-copy-tests.rs::one_shot_handoff_keeps_source_and_pages_original` now checks one-short/exact draft funding and the typed fields. Independent Node Buffer materialization checked position 0, buffer 1, offset 4 and length 16,990; AJV and the SHA-256 oracle passed, and two Rust files parse. Rust law remains uncompiled/unrun; no FileWork gate changed.

## Prepublication view custody

`ViewMutationStage` now receives the entire completed private stage in one paid move from a vacated `Option`; the draft, physical pages and both original snapshot owners remain together. It refuses missing or occupied slots, a changed Source, closing owners or absent draft/pages. The next owner exposes same-Source read-only inspection and delegates reverse controlled retirement. No metadata is cloned or discarded: the earlier draft still defers nonempty name, extras or extensions. The bridge does not construct an event, mutate a destination or mount live FileWork.

The authored `view-copy-tests.rs::one_shot_handoff_keeps_source_and_pages_original` now covers short/exact custody grant, source slot vacating, duplicate refusal, original source/page addresses and typed input after handoff. Two Rust files parse and the independent AJV/Node byte/placement/draft oracle passes. The Rust law remains uncompiled/unrun. Remaining work includes bounded metadata custody, boxed actual mutation payloads, buffer-byte mutation encoding, multi-view ordering and publication atomicity.

## Actual create-buffer-view payload

`ViewMutationStage` can now settle an original construction of the real `GltfCreateBufferViewPayload` into controlled retirement, moving its metadata-free typed draft into a funded `Box<GltfBufferView>` with an exact view-allocation capacity receipt. The source/destination owners and physical pages remain private; denied construction leaves the original draft in place, cancellation does not start construction, and reverse close retires any unsettled constructor and payload before the underlying stage. Metadata-bearing views still defer, without cloning or dropping their fields. This is a prepared payload only: no mutation event, buffer-byte mutation or user-visible publication is mounted.

The authored `view-copy-tests.rs::one_shot_handoff_keeps_source_and_pages_original` now checks one-short/exact settled construction and verifies the actual boxed payload fields. Two Rust files parse, and AJV/Node Buffer/SHA-256 confirms the independent fixture and typed field values. The native law is uncompiled/unrun; no release or native job was started. Remaining boundaries include metadata custody, byte-mutation encoding, multi-view sequencing and atomic publication.

## Prepared mutation claim

`PreparedViewClaim` transfers the whole settled `ViewMutationStage` once, keeping the actual boxed create-buffer-view payload together with its original physical pages and both snapshot owners. It refuses a changed Source, occupied receiver, missing input, unsettled construction or a payload whose retirement has started. A denied or cancelled turn leaves both slots unchanged; after claim, read-only inspection uses the original Source and close delegates the original reverse retirement. It does not publish an event or separate the view mutation from its byte input.

The authored `view-copy-tests.rs::one_shot_handoff_keeps_source_and_pages_original` now checks one-short/exact claim, duplicate and foreign Source refusals, payload box and page allocation identity, field values and close. The independent AJV/Node byte/placement/draft oracle passed; two Rust files parsed. The native law is uncompiled/unrun, and metadata-bearing views, byte mutation encoding, multi-view atomicity and real publisher handoff remain open. No Image, release or live FileWork files changed.

## Paired buffer/view plan

`PreparedViewClaim` can now fund a scalar `PairedViewPlan` without surrendering the boxed view payload, physical pages or either original snapshot. It rechecks the elected destination body, exact view extent, insertion position and physical length, and records the create-buffer versus append-bytes branch, destination ordinal, total physical bytes, final length and byte-mutation count. Existing-buffer count uses the live composite writer's 16 MiB chunk constant exposed only to tests; the plan orders byte mutations before the view. A cancelled or denied turn does not set the plan, and controlled close retires the receipt before the original owners. It is a plan, not actual base64 payloads, events or publication.

The authored `view-copy-tests.rs::one_shot_handoff_keeps_source_and_pages_original` now checks exact/one-short paired-plan grants and the fixture's elected buffer 1, 16,991 physical bytes, one append and final length 16,994. AJV/Node independently verifies fixture, layout, draft and five chunk boundaries. Three Rust files parse; the native law remains uncompiled/unrun. Advisory mutation WASI closure is 2,637/4,000 active lines. Metadata, actual byte mutation encoding, multi-view atomicity and real publisher handoff remain open; FileWork and release files were not changed.

## Original-page append encoding quantum

For the existing-buffer branch, `PreparedViewClaim` can now fund one standard base64 quantum directly from at most three bytes of its original physical pages. Each source-page traversal is quoted and performed under the original effect; the word stays privately pending until a separately paid one-shot output transfer advances the byte cursor. Independent 16 MiB append chunks are encoded separately, including padding when a quantum reaches the chunk boundary. The original pages, old destination and boxed view payload remain owned; the create-buffer branch explicitly requires raw bytes. A funded close first blocks further reads and retires any pending word and paired plan before the source owners.

The authored `view-copy-tests.rs::one_shot_handoff_keeps_source_and_pages_original` now checks denial, exact/one-short word handoff, first word and unchanged cursor on denial. AJV/Node independently verifies the selected bytes, SHA-256, chunk-boundary counts and first base64 quantum; two Rust files parse. The native law has not been compiled or run. This emits a single quantum at a time: an owned complete String, real append-byte payload, multi-view transaction and publication are still absent. No Image, release or live FileWork files changed.

## First complete append payload

The test-mounted prepared claim can now reserve a bounded chunk String under the original allocation effect, consume its already-funded base64 words into the String only with the corresponding cursor movement paid in the same turn, and move the complete String into the actual `GltfAppendBufferBytesPayload` under settled original construction. The private payload is exposed only when its constructor settles; no partial String or mutation event is published. Source pages, destination snapshot and paired view payload remain owned. Cancellation stops new work and reverse close retires the constructor, payload and String before the original owners. The create-buffer branch remains deferred.

The authored `view-copy-tests.rs::one_shot_handoff_keeps_source_and_pages_original` now drives the full 16,991-byte fixture through the first actual typed append payload and checks decoded bytes; this Rust test is uncompiled/unrun. AJV/Node independently verifies the same padded bytes and 22,656-character base64 round trip, and both changed Rust files parse. A funded payload handoff and subsequent-chunk sequencing are not implemented, so this is not yet a multi-chunk transaction or live Add. Metadata preservation, new-buffer creation and publication remain open; no Image or release files changed.

## Single-chunk append claim

`AppendMutationClaim` now funds a one-shot transfer of the intact settled append payload, paired create-view payload, physical pages and both snapshot owners. It requires the complete byte sequence to fit in exactly one append mutation, both constructors and retirements untouched, an empty provisional String and no pending word; incomplete or multi-chunk plans cannot be claimed. Same-Source inspection exposes the ordered pair without mutation, and reverse close delegates all original custody. No event or partial transaction is published.

The authored `view-copy-tests.rs::one_shot_handoff_keeps_source_and_pages_original` checks short/exact claim grants, one-shot refusal, original String/boxed-view/page addresses and reverse close. AJV/Node independently verifies fixture, base64 round trip, layout and chunk counts; two Rust files parse. The native law remains uncompiled/unrun. Later-chunk sequencing, metadata, create-buffer payloads and transaction publication remain open. No Image, release or live FileWork files changed.

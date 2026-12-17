# Draw range original snapshot holder draft

`.cache/drawrangesource` stages a new source holder which stores the exact captured local interaction identity, document generation and original `SnapshotRead<DrawingSnapshot>`. Its higher-ranked callback reborrows the snapshot for a single paid turn without letting a snapshot reference escape; it rejects a stale identity, revoked read or closed owner. `begin_close` seals access and its close uses the existing original snapshot retirement admission and box ladder. The actor must supply identity, generation and read from one serialized source capture and still validate activation, body, tree, expansion and selection scope at commit. Nested callback allocation and output custody are the caller’s responsibility.

The ticket `draw-range-source-standalone-test.rs` uses explicit stand-ins to test denied work, foreign/stale identity, callback marker, cancellation and staged release. The small test compiled under `repo capacity run ... repo tools exec rustc -- --test` with a mock visibility warning. Invoking its binary through `repo capacity run` encountered the Rust image’s 0-byte hard watermark and was stopped; the test was not run and no actual framework owner, actor capture or physical allocation validation is established. The fixed-position cursor rewrite remains pending. No live product source changed.


The fixed-depth owned ordinal draft is staged alongside the source holder in `.cache/drawrangesource`. Each borrowed row is looked up using `PagedList::get_source_step` with the remaining work allowance and charges its reported work. The latest metered lookup stand-in harness compiled and passed both tests through capacity-managed execution: cancellation and paid close, and blocked-row retry with ordered open-group traversal. These use stand-in owners and are not real Draw crate or retirement integration tests.

The draft reconstructs ancestor prefixes on each turn. Repeated allowances too small to reach the next row can therefore starve it even though each lookup is paid. Persisted traversal progress or a sufficient explicitly admitted lookup allowance is required before integration. Groups at maximum depth are conservatively rejected, including closed groups. Actor capture, independent commit authority, funded output ownership, and real framework tests remain outstanding.


The whole-path safeguard draft exposes a conservative `minimum_reborrow_work()` using PagedList radix height and index-digit maxima. An underfunded turn returns before prefix replay with zero work; the scheduler must grant that bound plus callback work. This does not guarantee progress if that grant cannot be admitted. The following exact sources compiled with managed rustc and passed all three capacity-managed stand-in tests, including the underfunded/admitted case:

- `.cache/drawrangesource/tree/✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🌳️visible-range/🧭️ordinal/🦀️.rs`: `4172673ac4683522be5aeb0211f1c389305ec6efa567007a0ba2e697bd65051b`
- `.cache/drawrangesource/tree/✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🌳️visible-range/🔒️source/🦀️.rs`: `075426622f22ca96f90a5bcc9f19a84edb6ae002d4d71d8f5e80c2708dc1c26f`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END/draw-range-source-standalone-test.rs`: `832de05d3c870e3d12a699dc5e7751048ea4cc5e758a520176ac0a20a95db2d1`

These stand-ins do not test the actual Draw crate, PagedList implementation, or physical retirement. Prepared target custody and actor integration remain unimplemented.


Prepared target custody audit: `protocol::DomainSelection` owns `granularity: String`, `ids: Vec<String>`, and `anchor_id: Option<String>`. The ids and anchor must be raw authored layer IDs; canonical U+241F paths identify visible endpoints only. Drawing mutation application validates uniqueness recursively through Group descendants at `🧬️schema/🔺️diff/🩹️apply-delta/🦀️.rs:112-127`; that does not prove every imported or captured snapshot has passed the same validation, so unverified sources need a paid duplicate check or a validated source guarantee.

`PagedUtf8::to_string_owner_controlled` uses `NativeEncodeControl` and cannot simply consume the retained job effect. The interaction retirement frontier already drains each `DomainSelection` string and vector with exact release grants, but `InteractionRetirement` is private and the public factory is for a whole `InteractionState` under Store owners. A safe isolated candidate needs an explicitly admitted retained string/vector materializer and a public selection close/factory (or a fully funded whole InteractionState with Store-owned retirement). Neither a borrowed row nor an unfunded String allocation provides that authority. Actor compare-and-publish must still validate capture, expansion, endpoint and selection generations before moving ownership; cancellation/staleness must route the whole candidate to paid close. No custody implementation or physical allocator test is claimed by this audit.


Guarded follow-up: `prepared-selection-retirement.DRAFT.patch` adds a public factory that admits an owned `DomainSelection` into the existing paid retirement frontier. Base SHA-256 `dcf5cd34072c917d2036ea027cbc3d990ba78789a461c34ccced0708b3ae4cf3`; patch SHA-256 `f7d4750de004ece537a2bf24a5ac435d227eda4d8f0c58554c4e4afbd94c72cd`. `prepared-selection-retirement-tests.DRAFT.patch` adds physical allocation-release and insufficient release-grant checks on that frontier; test base `e436f7991fbf7ce54ae06f26a15d0589222454d85f3503955a332b139e4fcd6e`, patch `a7de2506c5bb11140c37a2d6071ac5570591ad4a03c6cc88cf315e2af07da4c1`. Both are uncompiled and unapplied. The test directly exercises the frontier, not the framed factory birth. This only provides a potential close seam, not funded target materialization, actor integration, or a duplicate-ID proof for imported snapshots.


Sparse `InteractionConfigMutation::SetDomainSelection { domain, selection }` can be retired without constructing a map: match the owned mutation at framed factory birth, putting `Some(domain)` in the existing retirement `text` slot and `selection` in the existing selection slot. The frontier drains the domain through `TextToBytes` and a separately funded `ReleaseBytes(domain.capacity())`, then the selection. The String header is inline within the already admitted retirement holder, not an additional heap allocation. Preserve original source on refused birth; test None/Some, empty reserved strings, zero/insufficient release grants, cancellation and physical receipts. This is a proposed integration, not applied or tested.


Raw target materialization draft: the caller supplies an empty DomainSelection whose id vector backing and anchor/granularity are already funded, and an independently funded empty String per target. The draft moves each supplied String into selection under retained copy/work grants and copies the real `PagedUtf8` chunk-by-chunk with paid `get_source_step`, respecting UTF-8 boundaries and refusing any write beyond the quoted original length or existing capacity. It performs no allocations. Incomplete strings stay in selection for paid cancellation retirement. Managed stand-in Rust tests passed three cases: unavailable slot/funding preserves original owner, Unicode chunk retry, and malformed length cannot grow the buffer.

- `draw-prepared-ids.DRAFT.rs` SHA-256 `d6695e6a69f53bf9f8b467102f5d22f9e0b7b34958b4da424e3d2689c2affff3`
- `draw-prepared-ids-standalone-test.rs` SHA-256 `79e9d75e990b7960f6242d8f27b805ac9942b441083ad05c8fca1c62ccd976a2`

This remains a prototype: its stand-ins do not exercise actual PagedUtf8, physical allocation accounting, factory retirement, or actor binding. The actor must supply and track truly paid backing, pin the same exact row across calls, validate complete endpoints/duplicates and all source/selection authority, check `row_incomplete()` before any publication, and pay the ownership handoff. `take_owned` intentionally supports partial candidate retirement and must never be treated as proof of readiness. A grant large enough for a source lookup and a whole UTF-8 scalar is needed for progress. No live product source changed.


Original-string birth draft adds `begin_original` and `reserve_original`: an empty String enters an already-funded vector slot under copy/work authority; a later effect checks a capacity demand and calls real `semio_framework_value_persistent::work::RetainedWorkLedger::reserve_string`, preserving the allocation marker and actual-capacity receipt. Incomplete ownership stays in the candidate for retirement. The exact ledger implementation and native physical-heap check live at `🧰️framework/🔨️modules/🌱️value/📋️list/🔗️persistent/🎟️work/🦀️.rs` and its `🧪️tests/🦀️.rs`; they are not compiled into this stand-in fixture. Managed stand-in compile and four tests passed, including denial before work and capacity receipt.

- `draw-prepared-ids.DRAFT.rs` SHA-256 `8472816c848986e80939996d07d9f0182d9c3e51f84a3d5362a1b5c6948095b6`
- `draw-prepared-ids-standalone-test.rs` SHA-256 `85bff5e6ffedaecd0560081e6afba6cf2c966bcbf1cd577276a82073ff89d01c`

No actual crate integration or native allocator/retirement test has run for this wrapper. The actor must fund the vector backing, account the wrapper receipt into the original retained wallet, enforce source/row identity and completion before commit, and retire on refusal or cancellation. The source remains an unapplied ticket draft.


Vector birth follow-up: `reserve_targets(maximum, effect)` funds a bounded, initially empty original ids vector with `RetainedWorkLedger::contiguous` and the effect allocation marker, reports observed backing capacity and the copied logical limit, and rejects underfunded turns before work. The logical target count remains bounded by the requested maximum even if an allocator grants extra slots. Managed stand-in compile and all five tests passed, including vector capacity denial and receipt.

- `draw-prepared-ids.DRAFT.rs` SHA-256 `3c2c862d7535154d6b8cf2198e1d7588ab6e85e2736fc14612c1f9091f055962`
- `draw-prepared-ids-standalone-test.rs` SHA-256 `eac5980cd7373b5a5493914f25324a1efed9f23968f1146a8c2632b00cb38198`

The ledger and allocator are mocked in this test: this does not establish real physical receipts or actual actor/retirement integration. Captured source binding, paid ownership handoff, completion gate and stale/cancelled cleanup remain outstanding.


Incremental disclosure scan draft: `draw-disclosure-probe.DRAFT.rs` uses the staged command `ExpansionRows::row_work`/`row` to validate all sorted entries one at a time, retaining only an index and match value. It defaults an absent key to authored open=true and does not finish early after a match, so malformed later entries still refuse. An externally paid callback must compare the exact canonical row path; the actor must pin the same request, row and expansion revision. Managed stand-in compile and three tests passed for match/default, a late malformed entry, and budget/comparator retry.

- `draw-disclosure-probe.DRAFT.rs` SHA-256 `33fe3e5906939311952db8fc505e40251e7e720ab8bbc67aa1fcd38ef58ceef9`
- `draw-disclosure-probe-standalone-test.rs` SHA-256 `196df530f989a49b04b6c9918e8a08826e58d38674f2cf12470ebaed24758d26`

This is not a completed authored traversal factory: it does not yet resolve ordinal ancestors to real paged IDs, implement the comparator, connect selection materialization, or produce a Ready candidate. The stand-in expansion parser and effect are not production integration tests. A comparator that returns pending repeatedly causes paid revalidation of the same entry; scheduler liveness needs a sufficient combined work grant or a separately resumable source-owned comparator.


The full expansion scan per row is superseded: `draw-disclosure-index.DRAFT.rs` validates the immutable ordered expansion once, then performs binary search per visible row using exact canonical-path byte-order comparison supplied by a resumable paid callback. It is O(expansion validation + rows × log expansion), excluding path comparison work. State keeps no source references; the actor must pin the exact request, row and scope. The stand-in test compiles through Rust code generation, but linker output failed ENOSPC, so no test passed result is claimed. The real paged path comparator and authored walker integration remain open. The older `draw-disclosure-probe.DRAFT.rs` is a superseded O(rows × expansion) proof and must not be composed.

- `draw-disclosure-index.DRAFT.rs` SHA-256 `322959b32e03cd4c920454b1421256d21cd551a5ddd2f647fb2ba74f5f7906b5`
- `draw-disclosure-index-standalone-test.rs` SHA-256 `353eb3ec4fb0b36201d3aa9479a1ed30b17aae5c2c5245d7a9a1652a31c6a2bb`


Paged ordering draft: `draw-paged-path-order.DRAFT.rs` keeps fixed byte/segment/chunk state and reborrows the exact pinned row and midpoint key to compare `key` with the canonical path in UTF-8 byte order. It charges real `get_source_step` lookup work and batches within each source chunk. The stand-in composed harness connects it to the validated binary-search callback and checks chunked Unicode ordering against Rust byte-slice ordering and 128-entry lookup. Managed compile failed before rustc with capacity database disk full, so no result is claimed.

- `draw-paged-path-order.DRAFT.rs` SHA-256 `42e47e55ea464d7b0cc737e481bee7c79b667ed55a2f66d25b78b628ea426fc1`
- `draw-paged-search-standalone-test.rs` SHA-256 `638661556833f4e83695305cdff04a9575c3be5c21bb7f82a26d88fb5dfe45ca`

Prerequisites: independently validate all authored ID segments before any early comparator mismatch, bind source row and midpoint across yields, reset cursor after midpoint changes, and aggregate comparator progress even when the binary search reports Pending. Full actor, real PagedUtf8, and retirement integration remain untested.


After space recovery the composed paged search stand-in compiled and all three tests passed under managed capacity. Tests include 25 Unicode group/row combinations against 29 key strings and prefixes, exact equality, chunked UTF-8 boundaries, standard byte-slice ordering, and a 128-entry binary-search midpoint retry.

- `draw-paged-path-order.DRAFT.rs` SHA-256 `42e47e55ea464d7b0cc737e481bee7c79b667ed55a2f66d25b78b628ea426fc1`
- `draw-disclosure-index.DRAFT.rs` SHA-256 `322959b32e03cd4c920454b1421256d21cd551a5ddd2f647fb2ba74f5f7906b5`
- `draw-paged-search-standalone-test.rs` SHA-256 `ea0ba9bd36d6589badeacc60d9eefafc1c849bf85feaa9711dd9b5c8ce8d6009`

The comparator, paged list and expansion effect are exercised through explicit stand-ins; this is not a real framework PagedUtf8 integration or physical receipt proof. Complete authored segment validation, exact source and midpoint binding, nested receipt aggregation, and actor integration remain required.


The staged `🧬️path/🦀️.rs` lends authored ancestor IDs from the exact borrowed snapshot to a same-turn callback. It bounds depth to 128, checks sufficient whole-path work before any lookup, pays actual `get_source_step` work, and rejects invalid ordinals and non-Group parents. Managed stand-in Rust compile and both tests passed (nested group IDs, insufficient grant, non-group refusal).

- `.cache/drawrangesource/tree/✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🌳️visible-range/🧬️path/🦀️.rs` SHA-256 `a27c831cf41d7a5190e54889a8aec2e14f8bd6c97222659abef6b4dc0b4f6785`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END/draw-ancestor-path-standalone-test.rs` SHA-256 `86e710632227e9220469fc1467ad207c8a44f60d291aed7bf86fc5f3180e2ee4`

The stand-ins do not verify actual Draw model or real PagedList integration. This is only an ancestor reborrow seam, not a finished visible traversal or candidate producer. Semantic row counting, segment validation, expansion binary-search composition, materializer, receipt aggregation and actor ownership are still open. Reborrowing the whole prefix requires a grant at least as large as the explicit bound.


The binary-search draft now reborrows the original effect with its own scalar copy reservation removed and forwards comparator progress on Pending. On a completed comparison it adds the search-state receipt, rejecting comparator progress outside the child grant. Managed composed stand-in tests pass four cases, including exact reduced copy grant and Pending/completed receipt propagation.

- `draw-disclosure-index.DRAFT.rs` SHA-256 `29039e6de103a634f453511e4d3affb373dc7dd615e0d12e81717b86ec8186b6`
- `draw-paged-search-standalone-test.rs` SHA-256 `bae5d7aca781b1ad79679289ee8773b46eeded25eb3b487c740f06e45e4cfe1f`

The reborrow is mocked and does not prove real effect semantics; other nested stages, the full authored walker, semantic row counting, actor integration and source validation remain unimplemented. Earlier standalone index-only harness uses the prior callback signature.


Visible-range DFS control draft: `🚶️walk/🦀️.rs` owns the staged ordinal cursor and retains one active row across funded classifier and collector yields. The classifier supplies endpoint matches and the disclosure decision; included rows are appended before the ordinal is accepted, and the semantic visited count increments once on acceptance. Original anchor can follow focus. Fixed-depth source traversal skips closed group descendants through ordinal `open`. The wrapper reserves scalar copy budget, reborrows reduced grants, and returns nested progress; no actor ownership or wire is mounted. Managed stand-in Rust tests passed for a collapsed group, nested visible preorder with reverse anchor, missing endpoint, and exact staged receipt totals across five turns.

- `.cache/drawrangesource/tree/✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🌳️visible-range/🚶️walk/🦀️.rs` SHA-256 `b2624ca83e8d7c06bafeba3e445f52a8f47eb9dd9acb0e11b6c8bc03467ea014`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END/draw-visible-walk-standalone-test.rs` SHA-256 `9bc55938b94367ef728de32bbda83d096799a241b28f70454d9e52d03bc72ecb`

This remains an unapplied draft. Classifier and collector are injected callbacks, not yet composed with the staged expansion search, paged comparator or materializer. The fixture mocks real effect reborrow and Drawing model, so it does not prove real shared work accounting, physical allocations, duplicate-ID validation, error recovery, actor scope/retirement or full end-to-end Ready. Root disclosure must be validated externally, and the ordinal whole-prefix minimum work grant remains required.


The guarded stage now composes validated expansion, root disclosure, authored DFS, paid row classifier, paged path ordering and raw-ID/anchor collector into `DrawRangeWorker`. `advance` borrows the same factory-owned decoded command each turn and returns `WorkerTurn`; `take_selection` returns the moved selection plus its retained receipt only for Ready commit or a sealed cancellation, while `source_mut` exposes the original source retirement ladder. The supplied selection must already carry paid `stroke` granularity; target vector birth requires one explicit grant of `maximum_targets * size_of::<String>()` capacity. The classifier reset reserves `size_of::<RowClassifier>()`.

The full composed stand-in Rust harness compiled and passed three tests: reverse range over a closed group and an open nested group, collapsed root refusal, and stale/cancelled candidate handoff. The classifier and raw-anchor collector also passed their focused stand-in tests.

- `draw-range-worker-stage.tar` SHA-256 `f03a0de6fd4339d0ee4a21c6f1c77f7b24046b07e8765c90fdf33fd059a671aa`
- `draw-worker-standalone-test.rs` SHA-256 `4d57037880f105c6c996e82948584a81b09142d12379890c2777f941444b91c0`

These are stand-in Drawing types, effect reborrows, PagedList and allocator, not a production crate build or physical allocation/retirement proof. The factory must pin the exact typed request and authenticated activation/expansion/selection scope, fund initial holders and root grants, retire source and rejected selection, and own progress/cancellation. Actual schema/module mounting, duplicate-ID proof for imported sources, real retained receipt/allocator tests, source revision checks at commit, and black-box acceptance are outstanding. No live product source changed.

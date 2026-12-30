# Native Layout JSON open investigation

Tender's `publish_layout` writes a `layout.layout` JSON snapshot and embeds its Tender in `dataFields`. Layout's `parse_layout_document` uses the framework JSON decoder with `JsonMemberPolicy::Reject` and verifies the schema. `LayoutSnapshot::references_drawing()` identifies document and page Drawing members: those child artifacts are not included in the bare JSON. A natural codec must refuse such snapshots on open and save unless it can carry the child closure. External links remain part of the snapshot.

Layout's separate `importDocument` action accepts JSON, SVG, DXF, DWG, PDF, IDML, STEP and ZIP. Its JSON importer invokes the same typed parser; richer imports can also prepare Drawing children. This workflow remains unchanged. `layout_io()` declares JSON in its import and export formats and separate typed media ports; the generated component currently has no editor natural-file codec.

`ArtifactEditor` defaults to no natural codec and no controlled decoder. Its synchronous route refuses inputs longer than the contract's per-step work budget. The natural-source contract grants 4,096 work units per step, so the synchronous route admits at most 4,096 bytes, well below current Tender Layout samples of approximately 48–72 KiB and not sufficient for the 2 MiB limit. Actual admission may also be bounded by the chosen transport contract.

Tender's `build_buffered_natural_decode` advances a byte counter in slices but invokes its complete parser synchronously on the final turn. It handles a `Vec<u8>`, not a paged source. Therefore it does not provide a genuinely incremental Layout parser or meet the progress and cancellation requirement for large inputs.

The original paged natural-file route requires a codec with `binary: true`, both when issuing a capability and when admitting a source. Layout JSON is text. Layout has no natural-file decoder today. The framework has `OriginalJsonReceiving`, and Layout's clipboard uses it with typed source custody, but no existing adapter was found that receives a `NaturalFilePagedSource` into a Layout snapshot. A proper solution needs paged text admission, an original-source JSON receiver for `LayoutSnapshot`, bounded schema and child-reference validation, complete cancellation/retirement, safe snapshot encoding, and tests including a real Tender export above 4 KiB plus owned-child refusal. Then register the exact JSON codec and catalog/descriptor together. The existing JSON importer and media/PDF handling should remain independent.

No Layout codec or format declaration was changed in this investigation. The desired codec metadata has not been declared; use a unique Layout-owned format key, `.layout.json`, and `application/json` once the paged route is available.

## Paged text prerequisite

The original source gates now admit either representation when the mounted editor declares a nonzero `PAGED_NATURAL_SOURCE_MAXIMUM_BYTES`; the declaration's `binary` flag remains the exact codec value. The editor must implement `admit_paged_natural_file_decode_owner` and return a controlled original-source decoder. Opening still checks the exact mounted codec declaration, nonempty extent, byte limit, source ownership, controlled owner, and cancellation. The native and lifted editor registrations stamp the source limit as the hidden Open argument `pagedMaximumBytes`, separate from the paired codec metadata. The picker uses that explicit limit and chooses paged text even for files below its whole-media size ceiling. Unsupported editors do not advertise the budget. WIT already transports the representation flag unchanged.

Added boundary tests for source admission and neutral picker metadata cases checked against Ajv. The focused renderer test was requested through `repo test-file`; it remained queued waiting for host capacity at the time of this note. Rust and end-to-end verification remain pending.


## Paged receiver feasibility

The paged source holds a controlled PagedBytes owner. The JSON grammar itself supports paged reads, but OriginalJsonReceiving is hard-wired to a retained projection of Vec<u8>. A safe adapter can make a paid, bounded 2 MiB copy, use the existing Layout Clipboard PasteWire admission pattern to project that Vec, then drive OriginalJsonReceiving<LayoutSnapshot> and its typed handoff incrementally. LayoutSnapshot already derives NativeReceive and CanonicalJsonTree. After handoff, the schema can be checked directly and pages inspected incrementally for background Drawing members; links remain in the snapshot. Every partially built buffer, source projection, JSON receiver, typed output and factory must be retired on success, error and cancellation.

The native codec's encode_natural_file entry is synchronous; enabling its declaration without an independently verified bounded original export would expose an incomplete Save route. No adapter or codec was implemented or registered during this audit. The work remains: implement and test the paid copy/projection and receiver lifecycle with the real original-source authority; test progress, cancellation at every phase, malformed and large Tender documents and missing Drawing closure; provide a bounded Save producer before declaring both directions. The existing typed Clipboard receiver is a useful reference but is test-only for this specific receiving path and cannot directly consume the paged source.

The repository wrapper's renderer test stayed queued. The same renderer suite ran through Vitest and passed all 53 cases, including the oversized binary route with its existing source capability. The cancellation-source fixture now exercises both representation flags, and the picker cases include a 72 KiB text file, absent capability, binary fallback, extent, and transport availability. The parent task owns the next cached build check.


## Paid paged-copy prerequisite

A standalone PaidNaturalCopy stage now retains a bounded paged source, obtains a funded contiguous allocation, copies leaf fragments with actual paid byte/work progress, transfers a complete Vec and retires partial output, interrupted construction and the original source. Shared fixture laws cover multi-turn copying, cancellation cuts, extent refusal and a small work loan. The copy stage is not a JSON receiver or a registered Layout codec.

Verification remains incomplete. rustfmt parsed the new Rust source. The targeted repo test-rust invocation started unrelated generated-source producers and was cancelled. A direct offline test using framework/Cargo.toml initially failed because parry3d was missing; after dependency retrieval it proved to be the wrong workspace. Targeting the root Cargo.toml began a cold duplicate dependency build and was cancelled before this crate compiled. repo limits reports semio-plugin-decl-media at 328429/262144 physical bytes, 4876/4000 active lines, and 33/32 source files after the added module. The primitive needs an appropriate separate compilation unit or crate split and a successful actual-authority test before use.

The unverified PaidNaturalCopy module, tests and fixture have been removed from the compiled framework and retained in 🗑️generated/paid-natural-copy-prototype for continuing work. The natural-source module no longer declares or exports it; no copy-stage API is currently enabled. The full receiving and Layout codec work remains outstanding.


## Source-bound paged byte copy

A new low-level `semio_framework_value::paged::PaidPagedBytesCopy` cursor lives in the value-paged crate, outside decl-media. It binds a retained paged source and original work issuer, enforces an explicit byte ceiling, funds its contiguous backing, advances bounded leaf copies while reporting actual copied bytes and work, and supports transfer or paid cancellation and retirement. It does not own the source, parse JSON, or enable a Layout codec. The owning decoder must keep the original paged source alive and close the cursor on every exit. The target crate is within repository limits, at 213846/262144 physical bytes.

The native library passed a real offline Cargo check and the independent real-dependency lifecycle harness passed `cargo check --tests`; neither result executes the tests. The harness covers a shared JSON fixture, low work budgets and cancellation frontiers. The actual runtime test remains **pending**: running it began a cold rebuild of low-level dependencies and was cancelled under the no-duplicate-build constraint. The repository capacity wrapper also refused the initial check because 4.74 GiB was free while its disk guard required 13.5 GiB. A Hub package `--tests` check separately failed because existing test-only crates were not linked for this dependency package; the standalone harness avoids that configuration.

When a suitable build target and disk capacity are available, from the repository root run:

```sh
TASK_TICKET='/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️28/TENDER-ARTIFACT-EDITORS'
NATIVE_TYPES_TARGET="$TASK_TICKET/🗑️generated/native-types/hub" CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0 "$TASK_TICKET/native-types-cargo.sh" test -j1 --offline --locked --manifest-path "$TASK_TICKET/paged-copy-harness/Cargo.toml" --lib
```

The real typed Layout JSON receiver, source projection and factory handoff, bounded Drawing-member verification, complete cancellation integration, and bounded export remain separate work.

## Native shell source admission

React now reuses the same mounted-format plan for the early size check and the actual import. Text uses its explicit `pagedMaximumBytes`. A binary transfer does not require the text-only metadata. The 53 focused renderer tests passed.

The native desktop bridge carries the selected mounted format tuple, including the representation bit, through instance creation and source preparation. The kernel's structural gate admits both representations. The guest still checks the exact declared format, representation, extent and controlled source owner. The [four shared declaration cases](verify-native-text-source.py) passed against the actual selector and structural gate compiled in isolation. The desktop host was not built or mounted. The WGPU browser worker still needs its own adapter to the browser paged transport. Its existing bounded read now releases the picked-file token if a content probe fails.

The paid copy harness uses repository-relative dependency paths. The controlled Layout JSON receiver and natural Save producer remain required before enabling `.layout.json` in global Open.

`NaturalFilePagedSource` exposes a `ControlledRetirement<PagedBytes>` slot. Its `original()` method borrows `&PagedBytes`, while the new cursor requires an issued `RetainedCloneRef<PagedBytes>`. The decoder must either use an authorized source projection or reuse the existing `NaturalPagedRead` owner, which accepts the actual controlled input and already pays for each leaf read. Do not construct a clone lease from an ordinary borrow. `NaturalPagedRead` can return its source for retirement after normal decode or cancellation. The standalone cursor harness instantiates its own valid clone-source lease and does not verify this natural-owner handoff.


## Natural source projection experiment

The experiment in layout-paged-projection takes the untouched NaturalFilePagedSource through NaturalPagedRead, returns its real controlled owner, transfers the original PagedBytes into a funded RetainedCloneSource admission, and exposes its actual RetainedCloneRef. The controlled shell, intermediate admission, genuine source and any returned input remain held for cancellation/retirement. Its lifecycle fixture covers original-address preservation and cancellation at several handoff turns. It is not connected to the editor or registered as a codec.

PaidPagedBytesCopy now also exposes take_demand, close_demand and close_work_demand; its real-dependency harness passed an offline Cargo check after this change. Runtime tests still have not run.

The first real-type check of the projection experiment stopped at the unrelated semio-framework-job-receiving ReceiveScoped scope_funded pattern error. That upstream error was then fixed. A retry progressed beyond it but activated a broad cold testkit dependency rebuild; the library-only retry also began a broad dependency check. Both were cancelled to conserve disk and avoid a duplicate build before the experiment itself was checked. The experiment is therefore unverified and must remain isolated until it is compiled and its cancellation tests run. It still needs to drive PaidPagedBytesCopy, project the resulting Vec, fund an OriginalJsonReceiving<LayoutSnapshot> factory and source, validate schema and Drawing closure in bounded turns, and retire every resulting owner; no format should be registered before decode and encode are verified.

The shared receiving enum's `scope_funded` addition initially left one destructuring pattern and four existing constructors out of sync. The assembly now explicitly initializes the field at the existing callers without changing the prior budgeting behavior. The Bun/SQLite shared fixture verifies all four scoped callers, including both observed routes, and passed. The focused real-dependency check advanced past the reported E0027; it was stopped before the Layout handoff experiment compiled because the remaining graph would need a cold, low-disk build.

## Natural Save producer

Layout already implements the reserved, resumable `ArtifactEditor::build_media_export_job` hook. Its existing `LayoutMediaExportJob` admits only `layout:out` with `export-media:layout:out`, uses the selected first actual page and publishes its SVG-based `2d.layout` structured output. It does not publish the complete editable `.layout.json`. That job proves the host interface for operation-owned output chunks, source read identity, completion and paid retirement. A JSON natural Save needs its own declared port behavior and exact operation filter, a child-free snapshot admission, and the existing `TypedJsonCursor::document` with its approved retained chunk producer. Preserve the existing `layout:out` behavior when wiring the new natural codec.

The full-graph check encountered concurrent changes to the Store Backbone replay files. The temporary removal of unused, missing module declarations was reversed once new tests referenced those modules. Current peer work still references missing replay module files and an `inbox::parse_mutation_hot_source` re-export with no matching implementation, so the full component check remains unavailable. The isolate imports the actual NaturalPagedRead source and checks its job/value ownership API. It does not exercise the Store or plugin host.

## Current owned handoff evidence

The isolated paid-copy laws now execute successfully, including handoff to an independently retired contiguous owner. The separate real-job experiment also passes all three tests with the original Source effect on copy and the original Source retirement effect on close. It preserves the identity of the received paged allocation, copies a 50,000-byte input exactly, and retires the source and output under cancellation and completion. The first failing run established why a plain retired effect cannot supply this authority. The isolated package uses the actual NaturalPagedRead implementation and current transport type with real framework Job and Value APIs. Layout's JSON typed receiver, bounded validation and paired native codec registration are still pending.


## Original-source projection and copy lifecycle (latest)

The isolated layout-paged-projection experiment now composes NaturalPagedRead, a paid handoff into RetainedCloneSource<PagedBytes>, and PaidPagedBytesCopy. It preserves the original page address and uses the actual scheduler Source authority: copy and take run under with_original_source_effect; retirement runs under close_original_source_effect_step. The first integration run correctly refused an ordinary original effect because it carried no work-source issuer; the source-effect rerun passed.

The isolated offline runtime suite passed **3/3 tests**: the existing paged reader law, the original projection handoff with cancellation during handoff, and a 50,000-byte paged-to-Vec copy with funded transfer and retirement. The separate real-effect PaidPagedBytesCopy harness passed **2/2 tests**, covering interrupted close frontiers, 32-unit work turns, a denied allocation, transfer and independent Vec retirement. The isolated projection imports the repository's actual NaturalPagedRead file and uses the current 512 MiB PagedBytes transport type, but supplies its own equivalent job/value source helpers. It is not a full semio-plugin-decl-media or Layout editor integration.

The full media-backed check remains blocked by concurrent Store Backbone changes: it declares replay-large-source.rs, replay-source.rs and replay-ordinary.rs, which were absent during the investigation; another observed upstream E0432 concerns atomic-transport.rs re-exporting inbox::parse_mutation_hot_source, while atomic-inbox.rs currently defines only parse_mutation_hot. No replacement was synthesized. These live-tree conditions can change as the Store implementation is completed.

The complete receiver remains unimplemented: project the funded Vec into OriginalJsonReceiving<LayoutSnapshot>, fund the typed factory and its handoff, validate schema and Drawing-member closure in bounded turns, close all owners on cancellation, and implement bounded export before declaring the codec.

To repeat the isolated lifecycle suite from the repository root:

```sh
TASK_TICKET='/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️28/TENDER-ARTIFACT-EDITORS'
NATIVE_TYPES_TARGET="$TASK_TICKET/🗑️generated/native-types/hub" CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0 sh "$TASK_TICKET/native-types-cargo.sh" test -j1 --offline --locked --manifest-path "$TASK_TICKET/layout-paged-projection/Cargo.toml" --lib
```


## Incremental typed JSON receive (latest)

The isolated layout-paged-projection harness now drives a real paged source through NaturalPagedRead, a genuine retained PagedBytes projection, PaidPagedBytesCopy, an admitted retained Vec source and projection, a funded String retirement factory, and OriginalJsonReceiving<String> with WellFormed input. A 64,002-byte UTF-8 JSON string was parsed over multiple turns, transferred with its factory, and all receiver, factory, source, copy and output owners were retired. The receiver close requires with_original_invocation inside the authorized native close; a plain receiving effect refused with “retirement field requires its original producer invocation”. Copy and original typed take use source-bound effects.

The complete isolated suite passed **4/4 runtime tests**, including the reader law, projection cancellation cuts, a 50,000-byte paged copy, and this typed JSON success lifecycle. The test uses the real NaturalPagedRead source file and the current 512 MiB transport type, with equivalent job/value source helpers in the isolated harness; it does not compile through the full media crate. The typed value is String, not LayoutSnapshot. JSON-receiver cancellation/error frontiers, actual LayoutSnapshot and Tender fixture, bounded Drawing-member verification, the hosted editor decoder, and export remain unverified and unimplemented. No codec is registered. A LayoutSnapshot runtime attempt was not started: no Layout model rlib was present in the warm target and the host had about 3.39 GiB free.

Repeat from the repository root:

```sh
TASK_TICKET='/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️28/TENDER-ARTIFACT-EDITORS'
NATIVE_TYPES_TARGET="$TASK_TICKET/🗑️generated/native-types/hub" CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0 sh "$TASK_TICKET/native-types-cargo.sh" test -j1 --offline --locked --manifest-path "$TASK_TICKET/layout-paged-projection/Cargo.toml" --lib
```

### Typed receiving failure and cancellation (isolated harness)

The `layout-paged-projection` harness now tests malformed JSON (a trailing `!` after a valid 64 KiB JSON string) and cancellation after at least three receiver turns while the real `OriginalJsonReceiving` is in its Parse phase. The malformed case retains the actual `OriginalTurnFailure` and retires it through `ControlledRetirement`; both cases close the receiver, decoder, admitted Vec source and remaining retained owners. Receiver close uses `with_original_invocation(effect.work_source_turn(), effect, ...)` inside the authorized native retirement effect, preserving the scheduler's producer invocation. The existing successful typed handoff and independent output retirement remain covered.

The complete isolated suite passed **6/6** tests with the warm pinned target, using:

```sh
NATIVE_TYPES_TARGET="$PWD/🗑️generated/native-types/hub" CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0 sh native-types-cargo.sh test -j1 --offline --locked --manifest-path layout-paged-projection/Cargo.toml --lib
```

This validates a real incremental typed `String` receive and its lifecycle, not `LayoutSnapshot` or a registered natural-file codec. The actual Store source still declares absent `replay-large-source.rs`, `replay-source.rs`, and `replay-ordinary.rs`; `atomic-transport.rs` also reexports `parse_mutation_hot_source`, which remains absent from its inbox. No cold Layout build was attempted under the disk constraint. Further work must resolve Store independently, use the actual Layout model and validate its drawing-reference and encoding rules before registration.

### Ready-value cancellation ownership

A fourth typed-receive case cancels after the receiver reaches `ready()` and before `take_original`, then closes the receiver and its factory/source owners. This exercises retirement of the fully constructed but unclaimed 64 KiB typed value, complementing interruption during Parse and retirement after a successful handoff. The same warm command above now passes **7/7** isolated tests. It does not establish Layout-model or host integration.

The next source change is a controlled `NaturalFileDecodeCursor<LayoutSnapshot>` owner that composes the proven paged projection, paid copy, retained Vec admission, funded factory and `OriginalJsonReceiving` state machines, carrying the original output issuer through completion and handling each close state. Its funded admission must atomically consume the pending paged source and populate `NaturalFileDecodeOwner::Controlled`; only after its Layout-specific validation, encoding and host tests succeed should `LayoutPlayApp` opt into `PAGED_NATURAL_SOURCE_MAXIMUM_BYTES` and `admit_paged_natural_file_decode_owner`. The current harness is test-only and cannot itself be registered as that owner.

### Live Store recheck

A fresh source-only recheck found no `replay-large-source.rs`, `replay-source.rs`, or `replay-ordinary.rs` in Store Backbone despite their declarations. `parse_mutation_hot_source` still appears only in the atomic transport reexport, with no implementation in Store. The actual Layout snapshot contains the `references_drawing()` frontier for top-level and per-page Drawing members, but its model has not been compiled or executed by the isolated String harness. Available disk was 2.6 GiB at this check; no cold build was started.

### Registration eligibility recheck

`LayoutPlayApp` currently implements no natural-file codec or paged-owner admission. The editor trait explicitly declares a natural-file representation only when both directions are mounted; its default paged maximum is zero and default paged admission refuses the owner. The working receiver is still a ticket-only `String` harness, not a `NaturalFileDecodeCursor<LayoutSnapshot>`, and a Layout natural-file encoder is not mounted. Declaring a codec, a nonzero paged maximum, or a single-turn fallback now would advertise a path that cannot fulfill the format contract, so there is no independently safe registration change yet. Implement and verify the controlled Layout cursor and funded handoff/close first, then mount both decode and encode together with the exact codec declaration.

The concurrently visible Store Backbone still declares all three absent replay modules and reexports the absent `parse_mutation_hot_source`; no source repair was visible during this check. No cold build was started.

### Host-compatible typed handoff

The host cursor's `Complete` variant carries only the snapshot. The receiver has a purpose-built corresponding handoff: `OriginalJsonReceiving::take_owned_into` transfers the value and keeps its issuing factory under the receiver's `factory_close`; `take_original` instead transfers the value and factory together and is not the appropriate direct `Complete` handoff. The isolated suite now executes `take_owned_into` under the scheduler's original-source effect and native receiving control, closes the receiver and its issuer, and independently retires the handed-off value using `ControlledRetirement`, matching the host's generic owned-retirement policy. The complete warm suite passes **8/8**.

For a concrete production adapter, the real stages presently remain separately executable in `layout-paged-projection/lib.rs` and `typed-receive.rs`: paid paged source projection/copy, funded Vec-source admission and alias, factory and `OriginalJsonReceiving` admission, receipt-accounted incremental advance, `take_owned_into`, and original-invocation-aware close. The adapter must hold these states across `NaturalFileDecodeCursor::advance` turns, retain the native receiving action and any pending recovery, and implement `original_close_demand`/`close_original_step` for scheduler-authorized closure before `close_step` releases ordinary owners. It must report copied bytes and real accumulated work, and validate the actual `LayoutSnapshot` before delivering `Complete`. No assembled cursor or Layout-model implementation is claimed: the media host and Layout schema have not been compiled against this experiment, and the live Store blocker remains. Registration stays disabled.

### Layout-typed handoff draft

`layout-paged-projection/layout-handoff-draft.rs` contains actual Layout-typed source for the funded `take_owned_into` host handoff and a persistent original-invocation-aware receiver-close action, adapted from the real-effect isolated test. It is not compiled or registered: Store prevents validating the actual Layout graph without a cold build. This is a partial adapter, not yet a `NaturalFileDecodeCursor`: it still needs persistent source/copy, Vec admission, factory, parse/validation and complete cancellation retirement state, plus a correct early `original_close_demand` for the host, which queries it before calling the cursor's ordinary `begin_close`. The test's established 8/8 result validates the analogous String path, not this draft file or Layout.

### Persistent paged-to-Vec source draft

`layout-paged-projection/receiving-source.rs` now holds the original paged input, the paid bounded copy, copied Vec, Vec-source admission, retained source, and alias as persistent states. Each stage advances under the real Job source/effect; close retires alias before source, returned admission input, copy and any untouched paged input. A 72,000-byte fixture verifies byte identity and cancellation at 10 early cuts and completion using a 1 MiB per-turn copy grant. The full isolated suite currently reports **9 passed, 2 ignored**.

The ignored cases preserve a real unresolved smaller-grant regression. With a 64 KiB per-turn copy grant and a 72,000-byte source, cancellation before the first source step stalls retirement for at least 100,000 turns. A second isolated test proves that directly retiring the untouched `ControlledRetirement<PagedBytes>` stalls under the same grant without the new adapter (10,000 turns); at the observed frontier `next_demand(65536)` reports 1,681 copy bytes and depth 6. The direct reproduction has been executed with `--ignored` and fails. These are not verified for constrained production grants and must not be masked by a larger grant or used to enable registration.

Reproduce the direct failure with the warm command above, replacing `--lib` with `--lib receiving_source::source_regression::direct_paged_retirement_at_64k_copy_grant -- --ignored`. This is ticket-only experimental code; receiver admission/parse, Layout model, and the production cursor contract remain unassembled and unverified.

### Composed typed owner and correction to small-grant report

`layout-paged-projection/receiving-owner.rs` now composes the paid paged source and Vec admission with funded shared factory construction, incremental `OriginalJsonReceiving`, `take_owned_into`, retained result inspection/handoff, and original-invocation-aware closure. It persists the handoff phase because `ready()` becomes false after its first turn. Real scheduler tests exercise success with independent output retirement, malformed JSON and retained failure retirement, early and parse cancellation, cancellation during handoff, and retirement of an unclaimed result. The full isolated suite passes **17/17**, zero ignored, using the warm command above.

The preceding small-grant stall was a fixture error, not an established framework regression: it set 64 KiB as both the per-turn grant and the finite lifetime Source copy stock. The corrected tests use 64 KiB turns with 1 MiB finite Source stock and both previously failing cases pass. No framework retirement change was needed.

The owner is generic and exercised with `String`; it is not the actual Layout model or a registered `NaturalFileDecodeCursor`. The host wrapper still needs funded atomic admission, accurate progress and zero-progress Yield handling, its pre-`begin_close` original-close demand and settlement, and bounded Layout drawing-reference validation before handoff. The actual host/model build and full-format tests remain pending.

### Host adapter and prehandoff validation draft

`layout-paged-projection/receiving-owner.rs` now measures actual scheduler fuel and copied input; unfunded work returns `Yield`, and original close reports actual retained-receipt deltas. It exposes the revised body-aware `original_close_demand(body) -> Result<Option<RetirementDemand>, ValueError>` through the copy, input, receiver, factory and output frontiers. The isolated suite exercises both body zero and the real 64 KiB body during close. An optional validator borrows the receiver's actual `ready_output()`; success, refusal and cancellation tests retain a genuine alias and prove the validator releases it before handoff or receiver close. The full isolated suite passes **21/21** with no ignored tests.

`layout-paged-projection/natural-host-adapter.rs` is an unmounted source draft of the actual `NaturalFileDecodeCursor` implementation plus atomic funded paged admission. It delegates the measured progress and original close, and accepts an output-accounting provider until the framework's `JsonTypedOutputBudget` integration is available. The file itself has not been compiled against `semio_plugin` or actual `LayoutSnapshot`; the passing suite covers its reusable owner stages, not this trait implementation. A real Layout validator adapter, native output-budget enforcement, host trait build and end-to-end file tests remain required before registration.

### Typed budget integration and host draft update

The composed owner now constructs `JsonTypedOutputBudget` with an explicit output maximum and uses its allocation-ledger-scoped `advance` for the real receiver. Its monotonic `admitted_output_bytes()` is wired into the unmounted host adapter's `owned_output_bytes`; the adapter admission takes `maximum_output` separately from the input maximum. This budget conservatively charges typed-construction scaffolding as well as output, but excludes grammar and later canonical work. The isolated suite now passes **23/23**, including a composed-owner output-limit refusal before handoff and a successful result with nonzero accounted output.

The `NaturalFileDecodeCursor` and admission source in `natural-host-adapter.rs` still has not been compiled or executed with the actual plugin host or `LayoutSnapshot`; the passing result applies to the generic owner and framework receiving budget. The body-aware original-close quotes have been exercised through the generic owner with both body zero and the actual grant, and measured receipts are checked against the real `StepContext` deltas. A real Layout validator bridge and end-to-end host/model build remain necessary before mounting.

### Generic framework transfer

The reusable paid paged source, Vec admission, typed JSON owner, budget, validator protocol and natural-file host adapter now live under `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🗂️natural-file-and-media-artifacts/natural-json*.rs`, exported as `semio_plugin::natural_json`. The adapter accepts separate source and typed-output maxima; no Layout editor or codec is mounted. Existing direct framework dependencies were reused via the `pack::json` and `semio_framework_value::with_original_invocation` reexports, so no manifest or lockfile changes were needed. `repo limits` reported no near/over warnings for natural-file-media, value and pack.

The warm isolated harness includes the exact new production core and its real `NaturalPagedRead` source (the harness aliases the same public natural-source shape); **14/14 production-core tests passed**, and **37/37 total isolated library tests passed**, all without ignored tests. The checks cover paid original copy, multiple cancellation cuts, malformed and budget refusal, genuine retained validation borrows, original receipt accounting and successful output handoff. This does **not** compile `natural-json-host.rs` against the real host graph, nor the Layout model. Store source blockers and low available disk prevented a host build. Real trait integration, Layout validation binding and natural-file end-to-end testing remain required before any codec registration.

### Decode demand and intrinsic-byte admission

The generic source and owner now quote their next indivisible projection, Vec backing, retained alias, typed receiver, validator and output handoff through `next_work_demand`; `NaturalHostAdapter` forwards the quote to the existing host admission gate. Validators can provide their own demand, including Layout's retained validator. With a 72,000-byte paged source and a 32 KiB per-turn capacity, the scheduler test observes the exact 72,000-byte backing demand, verifies no allocation under the narrow grant, and resumes under a sufficient grant. A separate finite 32 KiB lifetime capacity test verifies that the original Source cannot admit that same demand. These exercise the real Job budget in the isolated harness; the actual host trait implementation has not been built in the host graph.

The generic owner also accepts an already-owned contiguous Vec without a byte-copy receipt. Its source progress reports the original owned extent, while receipts charge the actual moves and subsequent work. Scheduler tests cover direct-byte success, typed output-limit refusal, cancellation before the first turn and during source admission, parsing and handoff, and retirement of an unclaimed output. The complete isolated library suite passes **47/47** with no ignored tests; `repo limits` reported no near/over warnings for the framework crate. Actual Layout model and mounted host tests remain pending.

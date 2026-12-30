# Saved-head retained owner contract

The archive DecodeHead helper currently collects the entire paged SPR and calls current_history_head and P::decode_pack synchronously. HeadScan itself keeps a digest per edit and transition, clones the last head, and hashes growing per-commit buffers. This is not a bounded receiver even if the outer collection is removed.

RetainedHistorySourceFrames already verifies the original source in bounded paid ranges and publishes verified frame coordinates. A replacement must own it across turns, hold the source identity and exact ledger, and incrementally process only paid frame bytes. Locate the last head first, decode its fixed preamble as a bounded scalar, and stream-hash its state without copying. Then revisit verified frames to compute the edit prefix and transition and other bindings using semio_framework_hash::Hasher. Since binding places all transitions before all others, distinct passes avoid an unbounded digest vector. Maintain a streaming pending commit hash; finalize the chosen edit prefix at its exact count and count later transitions and others. No scan or finalization may outrun caller fuel or cancellation. The head state position JSON must use an original retained receiving decoder, and the snapshot source range must be retained for OriginalArtifactPackReceiving; that receiver currently accepts a contiguous slice, so paged sources require a source-aware receiving contract or a separately funded, cancellable retained copy with bounded retirement. Each partial owner, including a rejected or superseded head and decoded snapshot, must be retired on the original turn.

A correct result is valid only for the same immutable source identity and exact committed span. Stale, malformed, later-transition, or failed-snapshot heads fall back to replay, with all retained state closed before transfer. HydrationHead::state.clone and dropping a rejected HydrationHead also need bounded ownership at the handoff. Existing regression a_large_document_with_history_loads_through_the_paged_command_ingress requires the valid head fast path; simply disabling the helper breaks that contract.

Relevant implementations: history/🛬️decode/🗂️file/📚️frames/🦀️.rs, history/🦀️.rs HeadScan, store/📦️codec/📸️native-snapshot/🫴️receiving/🦀️.rs, store/🚪️io/📝️text/📇️head/🦀️.rs, plugin/🧵️instance/📄️docs/🦠️envelope/📥️staging/🪜️maintenance-ladder/🦀️.rs.

## Snapshot source tranche

PagedArchiveParent now accepts a verified immutable SPR range in place through select_verified_history_snapshot after its prior receiver and pending action close. Source identity, authority, extent and translated range start are preserved on every turn. Hashing reads at most its funded page budget, observes cancellation, and the declared PagedSnapshotReceiver handles decoding and retirement; owners without that receiver are refused before selection so the whole-Pack fallback cannot run. A shared JSON range corpus and Rust fragmented-source law cover bounds and identity. Bun Uint8Array.subarray independently checked all five corpus cases.

The Rust test command was cancelled before compilation because its new lane began fetching 709 crates and duplicated ongoing work. repo limits reports document-media already exceeds its compile-unit byte limit (281,836/262,144); the head-binding scanner and integration remain outstanding.

## Retained binding scanner

The new semio-os-history-head-receiving crate retains fixed streaming hash state while walking verified original frames in separate passes for the last head, edit prefix, transitions, and other binding records. Each turn publishes a receipt, checks the original source and native ledger identity, and closes frame owners through their own receipts. A verified result exposes a source-bound state span; RetainedHistoryHeadStateLayout then reads only the 52-byte state header in paid fragments and returns position and snapshot ranges without copying them. The scanner can be cancelled and closed after any turn. Shared fixtures cover absent, current, altered binding/state and short heads; the Rust law compares a third-party BLAKE3 digest and the original whole-history head reader.

repo limits reports the new crate and its manifests within limits. The attempted repo dependencies lock --scope cargo refused an undeclared lock scope; Cargo.lock was updated with the new package entry. A focused check began fetching 631 registry crates and was cancelled to avoid duplicating the active warm build. Rust tests remain unexecuted. Typed decoding and retirement of the position JSON remain outstanding: HistoryHeadPosition and its nested ledger types need NativeReceive and original retirement, and OriginalJsonReceiving needs a funded owned JSON projection.

## Exact-current job integration

RetainedHistoryHeadJob accepts only scanner-proven heads with no later edits; later transitions are already rejected by the scanner. Its layout result carries the original source identity, snapshot range, and covered edit count for the existing Store fold. It drives scanner and header parser through native receiving turns, verifies exact demands against a fixed no-allocation upper quote, and closes both owners through original retirement before publishing Ready. Its Source callback always constructs a complete local poll, so it has no nested pending callback to recover; complete Source refusals remain in the original job failure. The archive handoff owns mounting this draft.

The focused Rust tests have passed storage-lane admission but have waited over six minutes for the machine memory gate; compilation has not started. The scanner, job wrapper, and archive handoff therefore remain unverified.

## Reusable typed Pack receiver

Store codec native-snapshot/🫴️receiving defines ValidatedSnapshotRecordReceiving<T>: its paid admit_box returns an actual boxed PagedSnapshotReceiver with incremental record receiving, nested work selection, original recovery and bounded close. It requires DslOwnedReceivingRecord + BorrowedDslRecord + Send and an app-supplied bounded validation checkpoint. The adjacent tests derive DslRecord, DslReceiving and RetireOwned and prove paged original receiving against serde and a neutral record fixture. ArtifactStoreSnapshot implementations must explicitly delegate paged_snapshot_birth_demand and admit_paged_snapshot to this adapter with the authored envelope id; no production override was found in the framework tree.

The scanner library now passes the fresh one-job offline cargo check. Rust test execution is queued separately.

## Remodel Float32Buffer native receiving

Float32Buffer now selects generated DslReceiving with a type-level block marker. The generic BlockStatementReceiving delegates variant payload work to StatementReceiving, pays the Block allocation release before unwrapping, preserves the existing Block(Statements(Inline/Content)) shape and closes partial source, child and output through original retained turns. The borrowed receiving expansion recognizes the same block marker. A neutral Inline/Content corpus compares the existing wire shape with serde; an additional shared DSL effect-bank law drives both variants through denied grants, physical receipts and cancellation-frontier closure. The model crate includes serde_json as a dev-only oracle. repo limits reports no oversize unit; the model check and these new laws remain uncompiled due machine capacity.

The scanner test run eventually started, but compilation stopped before the tests on an E0502 borrow error in the concurrently edited DSL ordered-map receiver (line 109); its owner was notified with the split-expression fix. The scanner library check had passed before this shared dependency changed.

Float32Buffer’s prior BorrowedDslField advertised Value even though its actual Pack shape is a block of tagged statements. It now borrows a lazy Block(Statements) schema from the generated variant specs; the neutral law asserts the two borrowed keywords. Generic Option<T> borrowed shape appears to differ from its ordinary Block(Record(...)) representation and was reported to the coordinator for separate review.

Correction: Option<T> borrowed shape is already Block(Record(...)); its helper returns the record rather than T directly. Added a neutral optional buffer Pack law covering None, Inline and Content, comparing serde, ordinary Pack round trips, outer borrowed/ordinary optional record metadata and inner scalar/block shape.

## Stateful native snapshot validation

Store codec now exposes SnapshotValidationPolicy<T> and StatefulValidatedSnapshotRecordReceiving<T,V>; its indexed function-pointer policy retains the previous ValidatedSnapshotRecordReceiving<T> API. Policy birth is inline and paid, local/nested work and pending recovery remain delegated to their original owners, verified policy resources must retire before Ready, and cancellation closes policy before the decoded snapshot. Neutral cases exercise low-grant invariance, verification-before-retirement, early cancellation and box allocation receipts. This new tranche remains uncompiled.

The warm scanner test retry reached Cargo but offline resolution lacked rusqlite from the job testkit. An authorized online locked retry is now waiting for machine memory.


## Native snapshot receiving boundary

The retained native snapshot receiver and its stateful validation policy now form the dedicated `semio-os-store-snapshot-receiving` crate. The codec registry reexports its existing public API. The split removes the registry source-size overage. `repo limits` reported only the pending workspace lock entries; an incremental offline update is queued behind machine capacity. The scanner library check passed earlier; its focused test remains queued at memory admission.

The incremental online lock update succeeded, adding the local receiver crate without changing existing locked dependencies. A subsequent `repo limits` reported no near or over limits for the codec subtree.

## Static receiving-chain review

The split crate preserves the public export chain through the codec registry and Store root. Snapshot validation policy signatures align with the paged receiver wrapper. Assembly identifier checks cap input at 129 Unicode scalars, and the assembly component lookup now advances one binary-search comparison per funded turn. Compiler verification remains pending on shared capacity.

## SfM test unit boundary

Public two-view, five-point, loop-closure, incremental reconstruction, and lens-fixture laws now run in the SfM `public-reconstruction` integration target. Tests requiring private internals remain unit tests. Focused `repo limits` reported 3,939 of 4,000 active lines for the SfM test unit, down from 4,457, with no over-limit unit. No parent Remodel workspace or lock file was edited.

## Durable group test unit boundary

The existing deferred remote reprojection module now runs in the companion package integration target `deferred-reprojection`, using the same public fixture imports and original source. No production API, workspace, or lock file changed. Focused `repo limits` reduced the companion test unit from 286,290 to 239,531 of 262,144 source bytes; it remains near the limit. The new target has not been compiled or run.

## Retired browser snapshot cache inventory

Read-only inventory of `/Users/ueli/.rb/rc-bdc1/.cache/b` measured allocated blocks, not proven reclaimable disk space. Under `r/m/cargo/home/registry`, `src/index.crates.io-1949cf8c6b5b557f` occupies 1,029,664,768 bytes in 43,651 files, `cache/index.crates.io-1949cf8c6b5b557f` 141,414,400 bytes in 823 archives, and `index/index.crates.io-1949cf8c6b5b557f` 50,085,888 bytes in 705 files. Cargo’s CACHEDIR.TAG identifies this as cache; all 823 extracted registry directory names have a matching local .crate archive. This is evidence that extracted packages can normally be restored from those archives, not verification of archive integrity or a guarantee of available disk space.

`c/dependency-heal/438a8eab8bf728a9622d` occupies 24,117,248 bytes in 154 files, predominantly TypeScript 5.9.3 under node_modules. Its package.json and bun.lock identify the generated heal dependency install (TypeScript and @iarna/toml); reconstruction depends on the package manager and its sources remaining available.

A read-only process-command scan and lsof snapshot reported no open path or process command containing the snapshot path. Repo lease and capacity status did not mention rc-bdc1. These point-in-time observations do not prove absence of future or indirect users, nor exclusive ownership of the snapshot. No deletion was performed and no exact deletion target is asserted safe.

## Private pg dependency-cache inventory

Read-only inventory on 2026-12-29 of known generated cache paths only; all sizes are allocated blocks reported by lstat, not proven free space. `/Users/ueli/.rb/pg/.deps` totals 6,484,889,600 bytes in 231,061 regular files, excluding symlink targets. Its four dependency generations are:

- `2284918eb79014cc363f`: 1,811,116,032 bytes; the snapshot’s top-level `node_modules` symlink points directly here.
- `b2b112e7b49f312b8e3d`: 1,590,624,256 bytes.
- `262a864388e999ae3481`: 1,590,468,608 bytes.
- `e80bd393efa631b033d5`: 1,492,680,704 bytes.

Each contains node_modules, package.json, bun.lock, patches, bindings and a generated workspace directory. The lock and package manager provide a basis for rebuilding dependencies, subject to inputs, tool versions, package availability and workspace bindings; exact reconstruction and reclaimable bytes were not verified. Snapshot-local `.cache` has 37,249,024 allocated bytes, including `.cache/b` 23,986,176 bytes and `.cache/w` 13,250,560 bytes plus 1,712 symlinks. No unrelated source or user files were inspected to reconcile the reported 12.1 GiB total.

A point-in-time process-argument and lsof scan returned no match for `/Users/ueli/.rb/pg`; current repo and fleet lease/capacity data did not name that exact path. The snapshot has a local `.cache/b/c/claims` SQLite file dated 2026-12-26 and a queue directory, but their scope or current state was not established; a dependency bun.lock is an install lockfile, not evidence of exclusive use. `repo cache gc --help` documents a lease-aware collector and a dependency-generations area, while current `repo cache status` did not list the private snapshot path; coverage of this snapshot by that collector has not been demonstrated. No exact generation is proven safe to collect. Nothing was removed.

## Retained camera capture copy

`CaptureCopy` in session-products retains a moved ArcLease of the immutable snapshot, locates each requested original frame in funded turns, admits exact-length String backing storage under a physical grant and records actual capacity, then copies UTF-8 in bounded turns. It returns a CameraCapture and keeps the same source lease for later rows. Cancellation retires the locator, both partial String owners and the ArcLease through the mounted factory-ticket retirement pattern. A missing frame is a paid explicit terminal outcome; excess-capacity errors carry paid progress. The neutral fixture covers ASCII, Unicode, empty values, cancellation and repeated use; its byte lengths were independently checked with iconv-lite. Tree-sitter parsed the owner and test; a Rust compiler/test run remains pending, as does RunJob integration. The remaining focused limits finding is the separately added `semio-s-artifact-remodel-remodeling-lie` dev dependency absent from the Remodel lock.

## Provisional camera publication

`PreviewPublication` stages one uniform camera sample at a time, admits its vector and opaque key under physical grants, attaches the funded original capture, and only then appends the preview. It emits the typed trajectory mutation after all selected captures and derives controlled retirement for cancellation. Its cursor binds the first map allocation and count, so moving the enclosing view is supported while map mutation remains forbidden. The neutral fixture law covers denied grants, view movement, explicit captures, no early publication and paid retirement; its selected IDs were independently checked with zod/JS. Tree-sitter parsing passed; native compilation and RunJob wiring remain pending. Focused `repo limits` reported 3,820/4,000 active lines for the session test unit during ongoing RunJob changes.

The inherited camera sampler charges one logical Work for a `BTreeMap::range` lookup; its stable identity check also reads `first_key_value`. These searches have bounded machine-word tree height but may perform multiple comparisons. A policy that charges individual comparisons requires a retained search cursor or a conservatively funded search quote.

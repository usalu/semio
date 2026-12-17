# Funded XLSX Viewport Index Design

A standalone prototype reused `WorksheetCellCursor::advance_in` to enumerate explicit and implicit positions and held a two-level ordered coordinate-to-XML-path index, with a resumable row-major window cursor and a language-neutral sparse fixture. It was removed: normal mounted rendering cannot safely retain its standard `BTreeMap` because insertion, allocation, comparisons, and destruction are not charged to the original caller or paid through controlled retirement. No consumer used the prototype, and no Rust compilation or tests were run. The Rust cache volume was full.

## Required integration

- Retain the completed index in `ArtifactInstanceOperationOwnerHandle::with_inference_session`, using an `ArtifactInferenceSessionAccess` frame and a `RetireOwned` session. Its constructor, cursor progress, allocation, cancellation and close must be funded by the original `StepContext`; an ordinary global or per-render map is not equivalent.
- Build the sparse index with `WorksheetCellCursor::advance_in` over the authenticated original snapshot read. Use the existing `RetainedOrderedMapInsertCursor` and its comparison, movement, allocation and retirement grants rather than treating a tree insertion as one unit. Window lookup must similarly meter row/key comparisons and emitted records, with a resumable cursor, including windows containing many occupied rows but no matching columns.
- Key a completed candidate by the owning mounted instance, committed canonical revision, worksheet relationship/part identity and provisional generation. The key is an invalidation label, not a read lease: authenticate the actual original snapshot read before every build step and consumption. A mismatch or cancellation must retire the unpublished candidate and never replace the previous completed result.
- The cell-position index alone cannot render the grid. Incrementally validate workbook authority and preserve shared-string data and shared-formula masters, including masters outside the visible window. Index paths must be resolved only against their authenticated source. Vacant/occupied editor addresses and per-cell revisions remain governed by the existing address resolver; displayed paths are not mutation authorization.
- The viewer's synchronous `render_with_request_context` currently invokes `render_indexed` directly and has no worksheet-index job or pending renderer. Add an instance-owned scheduled work frame that drives index construction with progress and cancellation, and publish/trigger a rerender only after completion. Connect the viewer's exact admitted row/column window to the completed session. Separate committed and provisional sources; do not silently fall back to a whole-sheet scan on every scroll.
- Establish publication/change delivery for load, edits, undo/redo, worksheet relationships and shared strings. Invalidate conservatively on any source revision change until verified diffs support incremental updates. A revision-keyed rebuild is safe but still scales with the worksheet on each edit.

## Tests needed before wiring

Use JSON sparse fixtures with explicit and implicit references, duplicate coordinates, out-of-order rows, offscreen shared-formula masters, shared strings, malformed offscreen values and a Calamine oracle. Check bounded grant use through allocation and release, complete-only publication, cancellation, stale read/revision and provisional generation rejection, repeated window reuse without rescanning, viewport paging, edits/deletion/undo and concurrent instances. Compare index-derived paths and any address/revision results with the existing resolver. The removed prototype's bounded `WorksheetCellCursor` enumeration and row-major cursor shape can inform these tests, but its standard-map work accounting was not a valid proof of bounded lifecycle work.

## Array metadata on grid refresh

The editor previously scanned and overlap-checked the whole worksheet to label visible array anchors. Grid projection now uses the existing formula-child parser only for visible formula cells and binds the resulting range to the same physical cell and logical coordinate as its edit revision. The authoring and clipboard paths continue their whole-worksheet validation. The neutral range law compares local and full-scan groups for Strict and Transitional XML and checks that an invalid offscreen anchor does not interfere with inspecting a separate valid anchor. Native verification of this change is queued.


## Authored cell revision cost

The visible-cell collector already shares the worksheet prefix and the latest row prefix. Each new row still hashes all worksheet row headers because the ordinal is serialized before the siblings. Each occupied cell likewise rehashes the headers of its siblings in the row. The same byte order is implemented by the synchronous hash, the resumable cursor and the stable retained cursor. It also appears in authenticated clipboard, array, viewport and mutation wire fixtures.

An index does not remove this work. A production design must either retain a source-bound reusable hash projection that preserves the existing byte contract, or version and update all three producers, stored event contracts and fixtures together. A simple change to the viewport producer would make its displayed revision disagree with mutation admission.


The local array projection passed all eight canonical save laws, including comparison with the complete scan in both conformance profiles. The prepared worksheet's shared-string table also now serves occupied address hashes. The editor no longer walks the same shared-string part a second time to resolve visible references. The prepared table is read-only to callers, and the collector checks that its worksheet root is the original root before borrowing the table. The existing independent viewport fixture validates exact revision bytes for out-of-order shared-string indexes, mutations and physical duplicates.

The grid now builds its editable draft and its idle presentation together for inline and shared literals. This avoids reading or decoding the same shared-string entry a second time and avoids a duplicate string for ordinary text. The focused count law observed one lookup, and the original bilingual presentation and number-format window tests passed.

The current physical index package replaces the removed standard-library map with the retained ordered-map insertion cursor, paid array storage, and a source-bound window cursor. SQLite independently replayed seven first-physical coordinates and three window selections from the neutral fixture. The package's native ownership law is queued.

The mounted XLSX viewer still calls its ordinary projection directly. The document view exposes a paid original snapshot-read lease, and the mounted BIM inference path demonstrates retaining an inference-session access across scheduler turns. The XLSX index integration needs that persistent request owner before it can consume and eventually return the worksheet lease. Building the index from a temporary renderer access would abandon pending source custody when the render yields. The paid package remains separate from the viewport entry point while that lifecycle is missing.

The retained index ownership law passed on native macOS. It covers first-physical coordinates, source binding, capacity refusal, abort, and window reuse. The separate SQLite oracle matched the same neutral coordinate vectors.

The mounted grid now reuses the full worksheet child-header prefix and the latest visible row prefix by appending the ordinal after sibling headers. Address hashes keep all previous inputs. This removes the per-visible-row whole-worksheet header pass from the hot route even in the current renderer. The current projection still scans the selected sheet for extent, shared formula masters, and validation, and vacant actions still need a canonical sheet revision.

## Workbook preparation

The active editor and viewer share the selected worksheet preparation and the same workbook-part resolver. Formula master discovery and typed value validation now share the first namespace-qualified formula child found for each cell. The projection still validates offscreen values and resolves masters outside the window. The mounted retained index is a separate integration.

Both native physical index ownership laws pass. Injecting a repeated physical map key now refuses the incomplete index and permits controlled retirement. SQLite independently rejects the same repeated key, while worksheets with duplicate displayed coordinates still use the first physical coordinate as specified.

## Native dense edit grid

The actual editable table was rendered from decoded native files with 65,536 numeric cells and 65,536 shared-string cells. Three windows covered each workbook's start, middle, and bottom-right edge. Every six-row by eight-column materialization matched Calamine, including editable vacancies beside and below the used extent. The table reported the full extent and materialized exactly the 48 admitted edit bindings. The current native viewport admission has a node budget that shortens a 32-row request to six with eight columns. The model separately passed all 39 laws, including untruncated 32-row projections. Native render times were 63–64 ms for occupied numeric windows, 80–81 ms for occupied shared strings, and 131 ms and 168 ms at the vacant edge. The vacant edge requires the worksheet revision. The separate row-scope and smallest occupied/vacant binding revision checks passed.

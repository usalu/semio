# Original Worksheet Reference Location

`ReferenceLookup` takes the recognized A1 coordinate and enumerates its original worksheet with the actual retained `WorksheetCellCursor`, one work unit at a time. Every step authenticates the issued read, preview formula, worksheet part and coordinate; denial and cancellation do no work, and stale retirement returns its allocation-free state. Physical `Cell` and `Missing` results are deliberately provisional.

`audit-xlsx-reference-lookup.py` compiles the live locator and live worksheet cursor with shaped source effects, checks two physical locations and one missing coordinate with single-item grants, denial and stale retirement, and independently checks the corresponding workbook coordinates with OpenPyXL. It passed. No native build was run.

The locator now feeds `ReferenceLiteralCursor`, which owns a fixed-size decoder from worksheet-source. It scans unqualified type attributes, child qualified names and inherited namespace declarations one bounded turn at a time; it collects up to 64 text bytes without allocation and returns numeric, boolean, empty, spreadsheet error or unsupported. Formula children return unresolved even if a cached value exists. The exact original read, preview, formula and location are revalidated on every turn, and cancellation or a denied grant leaves state untouched. The numeric result remains provisional until array membership has independently been ruled out; no physical location is treated as an array-free blank. Values longer than 64 bytes conservatively return Unsupported.

The shaped actual-code law covers fragmented numeric text, errors, empty cells, booleans, foreign and matching namespace prefixes, formula refusal, oversized text, cancellation, short grants and stale close. An independently saved and loaded OpenPyXL workbook agrees on number, error, boolean and blank values. Scoped `repo limits` reported zero over; commands is near its predicted ceiling at 2037/2048 MB. No native build was run.


## Array Membership And Evaluator Admission

`ReferenceMembership` drives the existing worksheet group cursor and paid overlap storage against the same issued read, preview formula, worksheet part, and coordinate. It can retire partially grown storage after cancellation. A completed scan authenticates either array membership or absence; an array member remains Unresolved. The locator and literal decoder admit only matching membership proofs into an opaque authenticated result.

`NumericEvaluator::receive_direct` rechecks the exact source and proof inside a paid one-work-unit birth and installs the result in the existing evaluator owner. `status_on` rechecks Store freshness before answering; the ordinary close and retire path returns the owner. The direct evaluator is not yet mounted into the Base worker.

The shaped actual-code composition exercised number, error, boolean and absent-cell answers, pending membership, array-member refusal, stale input, short grant, cancellation, and close. Separate extracted real scanners passed one-unit group membership in both SpreadsheetML namespaces; the actual growth harness covered allocation, replacement and cancellation. An independently saved OpenPyXL workbook confirmed array anchor, member, absent and occupied cases; the formulas library independently evaluated three direct references. Scoped limits reported zero over and predicted commands memory 2021/2048 MB. These are detached shaped-source tests; no native build was run.


## Direct Work And Owned Scalar Cache

The standalone reference-work package drives the recognized reference, source-bound membership scan, physical lookup, literal decode, evaluator admission and answer handoff one paid turn at a time. It returns all resident owners in reverse order. A refused answer receipt seals normal advancement and keeps the emitted slot for original retirement. The Base worker, its dependency and locks are not yet wired.

`ScalarCacheRows` converts a still-authenticated evaluator answer into the actual `UpdateArrayFormula.cache` field type. It allocates the one-element vector using an actual allocation marker, allocates error text separately, copies at most one error byte per turn, and retires partially built strings, rows and backing on the original source. Empty evaluates to numeric zero; unresolved or unsupported evaluates to the absent cache field. Production scalar array evaluation only accepts a one-cell destination, so a caller must authenticate singleton cardinality before publishing these rows; this owner deliberately does not claim that proof.

The actual-source detached composition checks numeric, error, boolean, empty and unresolved results, denial of insufficient copy, capacity and release grants, allocator-marker receipt equality, and thirteen cancellation cuts. It uses shaped Store and recognition/membership issuance, while separate real group and growth tests and independent OpenPyXL/formulas checks cover those seams. No native build or Base mount was performed.

The shaped cache fixture additionally checks stale-source refusal, source-receipt refusal at each error-cache construction stage, and exact allocation counts: one vector for a scalar value, one vector plus one error string for Excel errors, and no allocation for an unresolved cache. It verifies the allocator marker agrees with the receipt; it does not prove recovery from a sticky real Store budget fault.


## Singleton Witness And Mutation Row

A paid into-slot placement capture now produces a detached singleton witness only for the exact original preview, lease, worksheet allocation and direct formula allocation; a multi-cell destination cannot issue it. A post-effect receipt refusal leaves the capture or witness unsettled and restricted to retirement. The authored inverse proof is rechecked against the same staged formula, original forward owner and insertion revision.

The staged cell hash uses the existing insertion revision cursor at the distinct `[sheetData,row,cell]` path; a staged cell with any additional attribute is refused, avoiding an unaccounted shared-string suffix. A cache mutation builder retains the supplied owned cell address and cache, checks the staged cell namespace, original worksheet namespace and part, path indexes, independent cell revision and cache value one unit at a time, and transfers the exact allocations into `XlsxMutation::UpdateArrayFormula`. Its source proof holds the original staged insertion and byte-checked authored inverse.

Detached actual-code laws passed singleton/multiple and refused-receipt cases, independent XML cell hash parity with cancellation, six corrupt mutation fields, allocation-pointer custody and original handback. The composed cell law shapes the authored inverse proof; its separate actual-code inverse proof law passed. OpenPyXL independently read a singleton array formula with numeric cache 7. The cell future still requires a genuine prepaid future/control driver; the new package, Base dependency and lock entries remain unmounted. Scoped commands limits currently report predicted 2059/2048 MB after shared concurrent changes. No native build was run by this work.


### Prepaid cell revision control

The reference-work cell future owns the original prepaid revision control and returns it with the authenticated proof. Its driver meters future allocation, polls, progress receipts, publication, alias return, and future release. The control frame composes the worksheet-read ControlBirth and ControlClose APIs and checks the exact returned Arc against the separately paid alias. `audit-xlsx-cell-driver.py` passes one-unit, cancellation, stale-source, and receipt-refusal cases using the real worker and a shaped issuer. `audit-xlsx-cell-control.py` compiles the real control frame and executes successful full handback and close with shaped control allocation; the framework ControlBirth/ControlClose implementation itself is not exercised by that fixture. Base registration, actual Store end-to-end execution, and a real-framework integrated control lifecycle law remain.


### Ordered row integration boundary

The cold `xlsx_append_recalculated_caches` computes workbook-wide affected array groups first, emits changed array cache mutations in group order, then scalar cache mutations, then possibly calculation-on-load. Each row is addressed against the preceding rows. The retained singleton direct-reference path currently has only the original worksheet and one staged anchor overlay; it cannot yet prove the global next row, a no-change result, later addresses, or end of stream. A funded mutation index plus shared overlay navigation and canonical hashing are required before advertising a normal-array row provider.

`CacheMutationBuilder` no longer borrows its completed cell proof: it retains authenticated input identity and the revision hash, and checks a supplied proof on every comparison and publication. This permits ownership alongside a movable proof without self-reference. `audit-xlsx-cache-mutation.py` moves the proof between builder turns and passes actual source-shaped single-unit comparison, foreign fields, receipt refusal and paid handback. The law uses shaped worksheet/issuer components and does not establish ordered workbook parity.


### Revision-view worksheet navigation

`WorksheetCellCursor::advance_in` uses the same `XmlRevisionView` root, header and child navigation as canonical hashing; stored-root `advance` delegates through `MaterializedRevisionView`. A detached actual-source law passes one-unit inserted-cell and replacement-view traversal, physical-tree parity and unchanged-root behavior. OpenPyXL supplies independent A1/B1/C1 coordinate expectations. The existing actual source-bound reference lookup law also passes after the delegation. These tests do not establish authorization for an arbitrary changing overlay: the caller must retain and authenticate the same effective view and provide bounded child/header projections. ReferenceLookup still selects the original worksheet until that owner exists.


### Authenticated insertion lookup

`InsertionReferenceLookup` borrows the exact published insertion proof, original-reference lookup, preview, formula cursor and snapshot for its lifetime. Each scan turn authenticates the original issuer, generation, revision, owner and coordinate, checks the proof root is the lookup worksheet root, and reconstructs the insertion view from the same proved node and site. It produces provisional positions only; array-membership and literal decoding are still original-root based. `audit-xlsx-insertion-lookup.py` exercises the actual locator, insertion view and cursor with a shaped issuer/proof, including inserted B1, one-work-unit progress, short grants, foreign issuer, generation and owner, and partial-scan retirement. It is not a real Store-issued integration law.


### Insertion-view literal decoding

The production literal decoder now traverses `XmlRevisionView` for cell, value and text children; the stored-root entry delegates to the materialized view. The insertion lookup retains the fixed decoder and provides separately funded admission and one-unit decoding against the exact proof and original issuer. Its result remains provisional until array membership is proved. The detached `audit-xlsx-insertion-lookup.py` law exercises an effective numeric value matching the OpenPyXL -25 oracle, a formula cell with an existing cache remaining unresolved, one-unit grants, denial, wrong issuer and a shaped stale source. The shaped proof admits a literal staged node that the production anchor proof itself would reject, so that case proves the view/decoder composition rather than real anchor admission.


### Insertion-view membership and answer

The shared array-group scanner now enumerates worksheet and formula children through `XmlRevisionView`; the stored-root entry remains a materialized view. The real ReferenceMembership binds either that original view or the proved root, staged node and insertion site on its first paid scan, rejects mixing modes, and checks the same issued read and proof when yielding insertion membership. InsertionReferenceLookup drives membership ownership and backing retirement and publishes a numeric result only after location, literal and membership settle; array members yield unresolved.

The actual-source scanner law checks one-unit B1:C1 membership, nonmembers and stored-root contrast against an independent OpenPyXL ArrayFormula/range-boundary oracle. The membership-owner law exercises actual admission and lifecycle with shaped Store and growth, including wrong mode, short grants and cancellation cuts. The composite insertion law uses shaped membership and Store but actual lookup/literal/answer logic, covering pending, denied, clear and unresolved results. A real Store-issued end-to-end law remains. Scoped `repo limits` reports inferences 4000/4000 active test-closure lines (near, not over).


### Ordered workbook entry transition

`WorkbookEntriesCursor` is the reusable metadata transition for later workbook inventory: it validates the workbook and sheet namespaces, scans authored sheet children in physical order, and yields borrowed name/relationship-ID entries until a separately funded caller acknowledges each one. The cursor is allocation-free and consumes no more than one granted unit; it detects a changed root address but requires its owner to keep that XML immutable. The existing WorksheetAttributeCursor is reexported through the mutations facade. The actual-source detached `audit-xlsx-workbook-entries.py` law passes Strict and Transitional, Unicode, foreign-root, zero-grant and held-ready cases; OpenPyXL independently confirms a three-sheet order.

This is not yet a source-bound workbook inventory: an outer retained owner must authenticate OPC workbook selection against the original issued snapshot, resolve each relationship to its worksheet and compose the effective array-group scans with funded storage and retirement. It cannot safely treat an arbitrary supplied workbook root as an authorized snapshot part.


### Original-issued workbook discovery

`WorkbookSource` retains a published insertion proof and reauthenticates its original issued read, owner, generation and revision on each turn. The real workbook relationship, OPC target and XML-part cursors select the workbook before the ordered-entry cursor runs. A caller-owned, pre-funded path slice is retained and can be exchanged for a larger slice in one paid step before target parsing; stale retirement returns the borrow. Authenticated accessors expose the workbook path and the currently held authored sheet name and relationship ID.

`audit-xlsx-workbook-source.py` executes the actual worker and cursor sources with shaped proof/issuer: Transitional preference, Strict fallback, two ordered sheets, zero grants, short-path exchange and resume, foreign issuer and stale retirement pass. This does not yet resolve each sheet relationship or prove worksheet targets and group traversal under a real Store-issued fixture.


### Original-issued sheet target resolution

`WorksheetTarget` borrows the held WorkbookSource entry and caller-funded path for its full lifetime. It uses the actual relationship owner/ID, target normalization, XML-part and namespace cursors, and yields an authenticated worksheet root, physical sheet index, authored name/ID and normalized path. The borrowed workbook cannot be acknowledged until the target closes. Each turn checks the original issuer; undersized target storage is exchanged in a paid step. It matches cold projection by selecting the first matching ID without filtering relationship type or visibility.

`audit-xlsx-sheet-target.py` runs actual source code with shaped issuer and package types: hidden and visible order, duplicate first ID, reversed XML-part order, missing ID, missing part, Strict and Transitional roots, denied work, buffer exchange and stale retirement pass. OpenPyXL independently checks hidden sheet ordering and first duplicate/missing relationship semantics. A real Store-issued law and the group-walker composition remain.


### Ordered worksheet group frontier

`SheetGroupWork` borrows an authenticated WorksheetTarget and selects the insertion view only when the target root is the exact original root held by the insertion proof. It first validates the entire worksheet with the actual group and overlap scanner, retires that pass’s scratch, then rescans in physical order with a fixed held-group frontier and explicit paid acknowledgement. This prevents a malformed or overlapping later group from allowing an earlier group to be published as validated. Scratch growth and retirement use the existing funded overlap APIs. The original collecting scanner remains unchanged in behavior.

The joined detached law runs actual WorkbookSource, WorksheetTarget, SheetGroupWork, group scanner and insertion view across two ordered worksheets, with shaped issuer and overlap allocation; OpenPyXL independently confirms the two array ranges. A separate actual-scanner law checks invalid overlap emits no ready group and verifies diagnostic/release retirement. The previously private vacancy retirement law was relocated into the registered worksheet-cursors law with a real malformed-array trigger and its behavior checked in the detached scanner harness. `repo limits` reports inferences 3982/4000 active test closure. This is a per-sheet frontier; affected/dependency classification, cross-sheet progress storage, shared-string/defined-name projections, and real Store/allocator native integration remain.

### Whole-workbook inventory continuation

`WorkbookEntryContinuation` holds the original workbook and entry authority without a self-borrow. `WorkbookInventoryContinuation` receives that owner and its `GroupInventory` in separate funded turns, reauthenticates their original issuer, and holds each sheet until the actual group scanner proves its complete ordered frontier was recorded. A paid acknowledgement count in the source prevents a suffix from being presented as a complete workbook; records are exposed through this owner only after workbook exhaustion and certified sheet completion. Group records use the real funded `PagedList` and retain authored sheet and anchor order. Reservation quotes are conservative and dynamically depend on the page-selector depth; a scheduler offering only one work unit forever cannot advance all page operations.

`audit-xlsx-workbook-inventory.py` passes actual workbook, sheet, scanner, inventory and continuation source with shaped Store and paged allocation: two ordered sheets, skipped group refusal, earlier-sheet omission refusal, insufficient grant, moved owner, complete observation and stale paid retirement. The composed source fixture has independent OpenPyXL range and sheet-order checks. This is not a native Store or allocator integration test. The consuming dependency traversal, scalar formula inventory, cross-sheet evaluation, effective overlay after later cache mutations and pinned cross-turn sheet session remain unimplemented; no affected-formula result or complete recalculation is asserted. Array creation already owns full-calculation property changes and a later retained publisher must not emit them twice.

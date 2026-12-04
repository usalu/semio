# Retained Array Anchor Construction

The staged `xlsx-array-anchor-cursor.rs` builds the actual uncached array anchor XML shape produced by `new_cell` in cell-nodes and the array-attribute additions in canonical-edit's `prepare_cell_insertion`. It moves caller-owned names, reference and array attributes, and formula text through five turns. The formula String allocation transfers without copying its bytes. Vectors are supplied empty with admitted capacity; their actual capacities and all owned strings must be accounted by the caller. A zero grant is inert, and cancellation recovers every input and vector at all five prefixes without cloning. The caller must supply the exact qualified names, r/t/ref attributes and canonical array range from a validated authority; the cursor does not validate these fields. The constant-depth cancellation routine returns ownership for separate funded retirement.

This is an isolated addition staged at the unique `new_cell` documentation anchor by `stage-xlsx-array-anchor.py`; the original `new_cell` and `cell_value_nodes` remain unchanged, preserving scalar values, cached formula handling and shared-formula behavior. It handles only the new, uncached array anchor, not replacement of existing cells or cached formula emission. This does not establish a bounded array mutation: name and attribute construction, input admission, exact inverse, parent-row construction, calculation properties, XML path lowering, Store preflight and publication remain separate work.

## Verification

`audit-xlsx-array-anchor.py` extracts the live `text_element`, `set_attr`, `cell_value_nodes`, `new_cell` and `qualified_like` bodies into a lightweight Rust harness. The cold baseline creates a new uncached formula cell with the actual helper and applies the same `t=array` then `ref` changes as the canonical insertion path. Staged output equals that baseline for prefixed and unprefixed element names and short and 16 KiB UTF-8 formulas. The test checks the formula allocation pointer is preserved and every cancellation prefix returns it with all input fields and empty buffers. Scalar number, boolean and cached formula smoke calls still use the unchanged cold helper. The harness uses minimal XML and value stubs, including a namespace matcher and text encoder stub, which do not affect the uncached new-formula baseline. It does not prove scalar/cache equivalence or fully test namespaces. The complete staged live source also passed the Rust AST parser and its exact unique anchor check.

The isolated test compiled the cursor against extracted helper bodies and simplified model types, not the owning workspace crate. No product file or build was changed. The builder trusts preformed strings and attributes; malformed values are accepted, so integration must generate them through the canonical names and range projection with admitted allocations. Recovery takes at most five fixed operations but is not yet a Store-funded incremental retirement API. Ordinary drop still bypasses explicit retirement. No independent package-reader test or mounted mutation was run.

## Exact anchor insertion site

The vacancy proof now exposes a borrowed, physical insertion site tied to its original worksheet address. It carries the original lexical parent name and the exact physical child index. For an existing row, the site also names that row's physical index. For a new row, the parent is the canonical sheetData and the child index is the new row. The preview and its normal forward planner share the original path proof. The accessor remains usable after the validated expression moves into anchor construction.

The independent ElementTree fixture agreed with all three extracted live Rust placement cases in both SpreadsheetML namespaces. Those cases covered inserting between existing cells, creating a row between existing rows, and appending in an existing row. The harness rejected a different sheetData path and a placement request with live scratch. It runs actual placement and probe methods with a shaped preview and worksheet cursor. The real array-create integration law also checks placement against the actual cold-planner anchor path, and checks that formula transfer keeps the same original worksheet. That extension still needs native execution.

The current paid formula transfer remains separate from the placement accessor. The accessor's error path can allocate a String, so it needs a static refusal and its own effect admission before it enters the funded registered worker.

## Exact sparse inverse

Array creation changes XML at precisely one physical child. It inserts an explicit-coordinate cell in an existing row or an explicit-coordinate row containing the cell. It rejects inserting where an implicit successor would move. Undo can remove exactly that added child once the Store verifies the actual post-create worksheet and the inserted anchor. The original XML order and implicit coordinate recurrence then return without rewriting original siblings. Undo must restore changed calculation properties before removing the child. Redo needs the original bounds and expression bound to the worksheet revision after undo.

The current inverse still copies the original sheetData as a replacement. A dedicated typed sparse inverse can reuse XML's child-removal grammar. Its schema and mutation codec must describe the two physical cases and validate the worksheet revision and exact inserted shape. This remains open along with retained diff application and the typed Store factory. The current native seal `190780b7c464` predates the new accessor and test. It is active in managed Cargo entry.

## Funded handoff

The anchor location, worksheet identity, and insertion probe now return static refusal categories. The probe reuses the vocabulary's allocation-free implicit coordinate check. Cold planners still convert failures at their own String boundary.

The original NumericPreview turn now checks the preview's snapshot allocation, source binding, Store lease, open overlap-growth ownership, generation and revision before attempting work. It admits the fixed result under one work item. A refused receipt cannot return a borrowed site. The preview carries no new mutable state from this read and a successful retry returns the same authorial placement. The detached shaped-host harness passed all three ElementTree cases, empty and short grants, cancellation, stale revision, a different lease on the same workbook and receipt refusal. An allocation probe shows zero allocations on each tested success or refusal. The live registered Store still needs to call this handoff through array creation.

The real placement law is registered at root XLSX as `array_creation_laws`. The focused filter is `retained_row_selection_matches_cold_creation`. Its source exercises six worksheet cases in both namespaces. This root integration executable still needs a managed pass.

## Funded anchor reference and name inputs

The validated placement now carries the anchor coordinate and complete array range in fixed inline ASCII storage. The existing cold insertion and inverse planners share the coordinate formatter. The base column conversion uses the same fixed-buffer arithmetic. The worksheet prefix cursor borrows its original lexical row or sheetData name and advances by one byte only after the actual retained work and copy grant admits it. This supports a very long UTF-8 prefix without copying it or scanning it in an unbounded turn.

The detached test compared four coordinate cases with an independent SQLite formatter and the original XML prefixes with minidom. It exercised the first and last Excel columns and rows, a singleton, ranges, and a 512-byte prefix. Zero-item, short-copy, and zero-fuel grants produced no progress. The counting allocator observed no allocations. The shaped original Store placement harness still passed all three placement cases and its refusal checks, and the three sparse inverse cases and 150 pinned receipt/cancellation checks passed again using the shared coordinate formatter. Scoped Rust parse and whitespace checks passed.

This changes the inputs to the retained anchor builder. Funded construction and retirement of the resulting owned XML strings and vectors, registered typed Store preparation, and mounted acceptance remain open. Seal `64fd8a361045` remains in Cargo and predates these changes.

## Funded XML strings

The anchor vocabulary now builds a qualified row, cell, or formula name from its original borrowed parent prefix. The same owner can build fixed attribute text or a borrowed coordinate. It reserves one empty String with an allocation marker, copies one complete UTF-8 scalar per work item, and transfers the exact String allocation only to a caller's empty admitted slot. Cancellation frees its remaining allocation under an exact released-byte quote. The prefix scanner now reports an explicit retained copy receipt for each funded byte and a zero receipt once complete.

The actual-code detached harness passed all four neutral coordinate and namespace cases, including a 512-byte UTF-8 prefix, the three element names, repeated short copy and capacity grants, successful transfer, and six cancellation cuts per name. The counting allocator observed one allocation per completed field. It confirmed the exact freed capacity on cancellation. An injected allocator failure recorded zero retained bytes, refused ordinary continuation and closed without releasing nonexistent backing. Invalid original names were refused before an owned name could be created. The harness uses a shaped effect rather than a mounted Store ledger. Rust syntax and scoped whitespace checks passed. The vocabulary source limit check reported 3,286 active lines against 4,000 with no violations.

The owned Strings still need a funded producer for the four empty anchor vectors and a source-bound handoff of the original formula into the existing XML anchor cursor. The active native seal `64fd8a361045` remains in Cargo and predates the new XML text owner.

## Funded XML anchor buffers

The anchor now has an owner for its four empty vectors. Each advance admits exactly one allocation, reports the actual retained capacity, and leaves earlier allocations in custody if a later request fails. One paid transfer hands all four original buffers to the XML anchor input without replacing an occupied destination. Cancellation releases the empty buffers individually in reverse order.

The detached test used the live buffer and XML cursor code with a shaped effect. It passed five cancellation cuts, four injected allocator refusal cuts, short copy, capacity and release grants, and occupied destination refusal. The global allocator measured the exact released bytes and no allocations during transfer or the five original XML cursor moves. The final XML fields agreed with an independent minidom fixture, and the original formula pointer survived into the finished node. The vocabulary closure measured 3,518 of 4,000 active lines with zero violations. Registered Store integration still needs to fund the complete ownership handoff, the cursor moves and output publication.

## Funded XML cursor moves and handback

The funded wrapper around the XML anchor cursor now quotes receipt of the original parts, each of the five structural moves, the final node transfer, and every cancellation step. Closing seals further assembly. It returns the unwound parts in a separate funded handback while the original formula and all four buffers are still available to their issuer. The surrounding Store job must settle those receipts, restore or retire original inputs, and publish the resulting edit.

The detached buffer harness now drives the actual funded cursor on the funded buffer path. It passed the success case, one-byte-short grants at every structural phase, and all six unwind cuts. Each cut returned the same expression pointer and the original empty buffers. The independent XML fixture matched the finished anchor. The older cold-anchor parity law passed again. The vocabulary closure measured 3,656 active lines against 4,000 with no violations. These checks use shaped scheduler effects.

## Composed anchor input

The new builder connects the original borrowed parent name and inline coordinates to the owned XML cursor input. It admits the prefix scan, the eight XML strings and the four vector buffers as separate actions. Once all twelve backing allocations are ready, one funded handoff moves the exact original formula and the prepared fields into ArrayAnchorParts. Cancellation before that handoff releases the exact remaining capacity while leaving the caller's formula intact.

The detached test exercised the actual input, text, backing and cursor code together against an independent XML fixture. It matched the exact name, attributes, range and formula, preserving the original formula pointer. One-byte-short copy grants refused every step. All 54 input cancellation cuts balanced actual allocator receipts, including partial text and vector ownership. The existing cursor unwind and allocator failure cases passed again. Vocabulary remains within its configured limit at 3,829 active lines. The scheduler effects are shaped. The registered Store command still needs the original formula loan, source-checked assembly and output publication around this builder.

## Original formula loan

NumericPreview now lends the verified placement and a guarded loan of its separately staged formula slot. It rechecks the exact Store read, lease, generation and revision, the original parent allocation and coordinates, and the formula pointer, length and capacity before moving that String into the prepared XML parts. This does not expose an interchangeable mutable String slot. If external custody is still outstanding, preview finish and original retirement cannot publish or return the preview.

Cancellation handback verifies the same formula allocation and uses the original retirement context, including a stale read from the same issuer. A refused assembly receipt leaves the preview marked as unsettled and the original parts resident for reclamation. The detached run compiled the live loan, placement and return guards with shaped Store effects and assembly state. It passed wrong lease and parent allocation, short grants, forged equal String, successful and refused receipts, and original stale handback. The existing independent placement cases passed again. Production still needs the original registered job to drive these steps and supply a successful publication or final-consumption receipt.

## Original input admission and retirement

The held loan admits the builder and advances each scan, text or backing stage through its exact original Store issuer. Readiness is checked separately from an empty next demand. Authentic retirement may close a staged builder after its generation expires, and an effect refusal keeps the original preview held. The live-method harness passed with shaped Store effects and assembly state, covering short grants, original expiry, wrong-issuer and placement refusal, a refused handoff receipt, and exact original formula return. The separately composed backing check passed all 54 cancellation cuts. Registered Store execution is still pending.

## Reclaim after completed node transfer

The funded cursor now records the original XML containers and formula allocation when transferring the completed cell. A paid return restores the cursor from those exact containers without allocating, then the existing bounded reverse steps recover the same original formula. Cursor retirement refuses while its node is outstanding. The identity check binds storage and fixed shape. The caller must keep the staged node read-only until return or publication.

The composed harness passed all 54 input cancellation cuts and all seven cursor retirement cuts, including cancellation after finished node transfer, wrong equal-content allocation, no allocation on recovery and one-byte-short grants. Scoped limits passed with vocabulary at 3,891 of 4,000 active lines. The real source-bound boxed node and publication lifecycle remain under integration.

## Stable paid slot for the revision worker

Worksheet-source now owns the anchor slot through native typed reserve, seed and Box transfer, with separate actual receipts. It keeps the original address through transfer, rejects a substituted empty Box and rejects retirement while the node or Box is still outstanding. Once the funded anchor reclaims the original node, the owner pays the exact vacant Box release. Before transfer, retirement removes the empty seed and releases the retained backing in separate turns. The insertion worker accepts the same Box<Option<XmlNode>> immutably.

The detached check ran the live anchor-slot and XML cursor code with the actual native typed allocation implementation and shaped grants. It matched an independent minidom XML fixture, retained the exact formula allocation, balanced the exact box bytes, refused short grants and substituted storage, and passed all four birth cancellation cuts and an allocation failure. The original Store driver and mounted publication have yet to run through this composed path.

## Movable input across scheduler turns

ArrayAnchorInput owns its coordinate lexemes and all incremental progress. The parent cursor retains only an allocation address and length for comparison. Each Store loan resupplies the verified original parent and the builder reconstructs transient text slices from that parent and its fixed coordinates. No stored pointer is dereferenced. The input can outlive an individual loan and stale retirement can release allocated fields without reading the XML source.

The composed harness compiles the live builder as Send plus static, rejects an independently allocated equal parent without doing work, and passes 54 cancellation cuts and seven cursor retirement cuts. Separate lexeme parity and Store-shaped formula-loan checks passed. The owner still needs the durable placement admission and one-action resumption that drive this state from the registered job. Scoped limits found no over-limit unit.

## Paid placement capture and resumed formula loan

NumericPreview stores the checked sheetData index, optional row index, parent allocation witness and formatted coordinates after one paid validation. Each resumed loan borrows the resident coordinates and reselects the immutable parent through the known bounded path. Opening that temporary borrow does not write retained state or consume the work grant. Forward actions recheck the original Store issuer, lease, live generation and original formula. Under original retirement, the same source can resume after the generation expires and release partial input.

The shaped Store law covered denied admission, an exact one-work capture, grant-free reborrow, a paid forward action, live continuation refusal after expiration and authenticated stale retirement. Independent XML placement cases and the existing formula custody and receipt-refusal cases passed. The root factory still needs to drive complete assembly and mounted publication from these owners.

## Reversible staging for a missing row

The revision insertion view inserts the supplied node directly. For a new row under sheetData, the input must therefore be the synthesized row containing the already funded anchor. FundedArrayRow transfers the original cell into a prepared row with one admitted fixed-size move and no allocation. Original retirement can detach the row and recover the same cell for formula handback. Separate row and cell storage identities reject an equal independently allocated staged tree.

Three independent minidom fixtures passed for unprefixed, prefixed and maximum-row XML. Tests checked original expression identity, short grants in both directions, a substituted row and allocation-free attach/detach. This stage uses shaped scheduler grants and an already prepared row template. The next seam is paid authoring of the inherited row QName, decimal row attribute and row buffers, followed by Store integration.

## Paid row-template authoring

The same movable input now prepares the new row only for an original sheetData parent, with a qualified row name, unqualified r attribute and decimal row number from the validated coordinates. It reuses the cell text and backing machinery and reserves only three strings and two vectors. A paid transfer produces the empty row without allocating. The formula loan admits and transfers that row only for an original insertion site with no existing row.

The live-method harness passed the independent XML fixture for unprefixed and prefixed names, the maximum row number, five allocations per row, invalid parent rejection, short grants and every partial retirement cut. It also drove the actual funded anchor and row wrapper together and recovered the exact original formula after cancelling the completed row. Shaped Store effects passed row admission and rejection at existing rows. Scope limits passed at 3,951 of 4,000 vocabulary lines. The registered Store command still needs to drive the mounted assembly and revision session.

## Worksheet preview continuation

The worksheet worker now transfers its original preview into NumericPreview and drives the vacancy scan with the same Store read. Resident outcomes are cleared in paid turns, growth requests are selected once and completed before scanning resumes, and scratch is returned before the next stage. A pending outcome can be cleared under the original stale issuer during retirement. The current vacancy cursors only emit a one-unit work requirement.

The focused shaped scheduler check passed grant refusals, every outcome phase and stale outcome retirement. The registered mounted-store fixture now drives the actual worksheet read through this continuation, stages the original formula and begins anchor input, then returns the same formula pointer and verifies the Store read count returns to baseline. That fixture awaits the next native verdict. Scoped limits and whitespace passed. Commands predict 1974 MiB under 2048 MiB.

## Composed staged insertion node

ArrayAnchorStaging owns the funded anchor cursor, stable Box backing, canonical insertion-site witness and optional row wrapper. It performs one effect per call, stages a cell or complete new row, and keeps the original insertion-site and box identities until handback. Expensive forward and reverse actions remain grant driven. The assembly refuses progression or close while the original box is outstanding.

The shaped law compiled the actual staging, native storage, cursor and row wrapper. It covered both site kinds, one-byte-short grants, a changed insertion site, a missing or substituted box, exact release receipts and all forward cancellation prefixes. It recovered the original formula pointer and optional row template. Scoped worksheet-source limits and whitespace passed. The source-bound command coordinator still needs to drive this stage and the insertion revision worker through Store effects.

## Original issuer drives staged assembly

NumericPreview admits the typed insertion target directly from its vacancy-checked original preview. OriginalAnchorStaging keeps that target during the funded assembly. The adapter verifies its original Store lease and snapshot owner before using grants. Forward progression requires a live read and an accepted prior outcome. Original retirement can recover the same parts, row and box after expiration and after a refused forward receipt without repeating that work.

The shaped law drives the actual original-effect helper, original staging, native storage and cursor. It passed wrong-issuer and short-grant refusal, stale cancellation and physical state after a refused forward receipt. The mounted fixture now admits and retires the typed staging target with the actual Store read; its native run is pending. Scope limits passed with commands predicted 2037 MiB under 2048 MiB. The command still needs the owned revision and mutation preparation bridge before publication.

## Formula handback and residual XML retirement

The original retirement now extracts the exact expression into a private holder before retiring the XML fields. It restores directly into the original ArrayCreationPreview and validates pointer, length and capacity. If the receipt is refused after the physical move, residual retirement remains blocked until a separate original turn acknowledges that the exact allocation is already back. That turn does not repeat the move or repost the refused receipt. The remaining fields and optional empty row use the existing typed Store retirement route.

Focused shaped original effects passed short extraction, changed preview, post-effect handback refusal, exact pointer recovery and a separately paid acknowledgment before releasing residue. Independent XML and backing laws passed again. The mounted fixture now drives the actual worksheet source all the way through funded row or cell construction, cancellation, typed formula return, XML retirement and original lease cleanup. A fresh native run must still execute the expanded law.

The worksheet cursor owner moved into the existing worksheet-source package, preserving the original commands API without dependency or lockfile changes. Two focused cursor laws passed. Scoped predicted commands memory dropped from 2037 MiB to about 1940 MiB under 2048 MiB.

# XLSX Transactional Preview

Recalculation and sheet follow-up edits use the central in-place applier for snapshots that are already owned by the planner. The XLSX diff now prepares only the package fields named by the diff. It carries forward the existing shared-string count rule and validates workbook authority before accepting the staged fields. An invalid result restores the previous fields. Applying an XML-only diff leaves the original OPC allocation in place.

An isolated harness compiled the current apply body against small package and part types. Six cases passed, covering no-op, OPC refusal, XML staging refusal, invalid combined authority, invalid XML-only authority, and successful combined application. The repository regression exercises an invalid content-type edit through the real central apply entry and verifies exact rollback and OPC allocation reuse. That new native regression is pending. Repo limits reported no overages. The underlying positional delta still copies the XML part collection when it changes, and full workbook validation still projects synchronously.

The previous native runner emitted two successful result groups, 13 library and 10 cursor tests, before the memory warden killed its command wrapper. That source snapshot predates the transactional changes. The host memory warden also killed the isolated Office descriptor build. The authenticated Hub matrix ended during project graph admission because the kernel identity owner was estimated to need 10,536 MB and the largest available fleet owner grant was 9,830 MB. The matrix reached no XLSX test. A fresh managed Office component iteration is active through the repository script and has yet to publish a new component.

The expanded mutation test had exceeded the aggregate compile forecast. The array creation law now has its own Cargo target and verifies behavior through public mutation admission and application. The focused limits check passed after this split. The general mutation test target now forecasts 1,771 MB against its 2,048 MB ceiling.

## Clipboard array application

Pasting an array formula now applies its forward diff into the clipboard planner's existing unpublished workbook. Subsequent clipboard edits and cache planning continue from that same workbook. The planner still surfaces the same creation errors, and a refused edit leaves its preview unchanged.

The current-source Rust harness confirmed that in-place creation produces the same worksheet and calculation properties as borrowed creation and that a repeated refused insertion leaves the worksheet unchanged. Five scanner and overlap tests passed in the same run, which also matched 6,005 OpenPyXL range cases. The native array creation law now checks the same in-place result and refusal on real workbook fixtures. The repository dry run resolves the split suite to the `array_creation_laws` target. Source limits passed, with base mutations at 4,000 active lines.

The managed Office iteration was confirmed live in native dependency compilation. There is no fresh served Office component or browser verdict yet. The Hub graph-capacity refusal and current native test gaps remain open.

## Workbook validation without materialization

Authority validation now shares the workbook interpretation path while discarding decoded worksheet values after checking each cell. It avoids keeping a second semantic workbook during edit application. Projection still returns every decoded cell and sheet, and both paths use the same relationship and XML checks in the same order. Validation still builds the shared-strings table and per-worksheet cell references.

An isolated harness compiled the current projection and validation loops with lightweight XML and OPC fixtures. It compared 300 sparse cells on 12 OpenPyXL worksheets and checked matching diagnostics for an invalid cell and a missing worksheet relationship. A registered native law compares the real authority and projection errors on malformed worksheet XML. Focused source limits passed. The managed Office iteration was still live during verification.

## Shared-string validation without text copies

Authority validation now counts shared-string entries and checks their XML structure without materializing their text. Workbook projection still assembles the visible text through the same namespace traversal, including rich runs and exclusion of phonetic annotations. Cell validation uses the full entry count, so references to an out-of-range index still fail.

An isolated harness ran the current rich-string traversal and shared table logic against 1,000 entries read independently by OpenPyXL. The projected text, entry count and malformed namespace error agreed. The harness used simple XML types and an identity escape decoder for its unescaped Unicode fixtures. The native regression also checks the actual projection and authority error for an out-of-range shared index. Focused repo limits passed, with base model at 4,000 active lines. The managed Office iteration remains live and the current native and browser gates remain outstanding.

## XML part document handoff

The XLSX XML part patch now takes the already owned document from the staged row and transfers it into the XML applier. It puts the returned document back before accepting or propagating the result, and commits the content type only after the document succeeds. The row patch previously cloned the document before handing it to XML. The XML applier still validates and prepares its own result, and the XLSX list delta still stages the complete collection when XML parts change.

A current-source harness instrumented the XML applier boundary and checked that it received the existing document allocation. Both edit and refusal paths passed, including unchanged document and content type on refusal. A native regression sends an invalid nested child edit through central XLSX application and checks its error target and exact rollback. Repo limits passed and the repository dry run registered the enclosing model suite. The Office command remains live in Cargo planning and compilation, with no publication result yet.

## Sparse staging of existing XML part updates

An XLSX diff that only modifies existing XML parts now stages copies of the addressed parts. The shared list delta checks duplicate base keys, applies successive patches to the same staged row in order, and reports missing or invalid targets before installation. XLSX refreshes shared-string counts against the original rows and swaps back the edited rows if workbook authority fails. The XML part vector and untouched documents retain their allocations. Structural changes still use the positional list applier.

A current-source harness passed six scenarios using the shared staging and XLSX apply bodies against small package and XML stubs. It covered repeat edits, nested patch failure, missing or retagged rows, duplicate base keys, and authority rollback, with pointer checks for unchanged allocations. The registered model law checks preserved part-vector and shared-string text allocations through a workbook XML patch. Source limits passed. The managed Office iteration was confirmed live. The latest native model law and browser replay are still outstanding.

## Shared validation of sparse and structural updates

Sparse staging and structural list application now use the same duplicate-key checks, modification lookup, and row-patch validation. Repeated patches still run in order, and any change to row identity is rejected through the common path. Operations that change list positions still use the structural applier.

The focused Rust harness compiled both shared paths and XLSX application. It compared sparse and structural results, duplicate diagnostics, fallback on insertion, and rollback and pointer preservation after refusal. It used lightweight package and row fixtures. A registered framework test also exercises repeated patches, missing-target diagnostic parity, and relocation fallback. Focused source limits passed.

The managed Office descriptor completed Cargo compilation, provenance validation, staging, custody and consumption. The guest build is active and had reached 270 compiled units with 30 reused in the last sampled build summary. It has not staged an Office component. Some units were held pending memory admission. A new served digest and end-to-end XLSX replay remain outstanding.

## XML child application copies

The shared XML child applier holds original nodes by reference while it applies modifications, removals and insertions. It transfers newly edited nodes directly into the result and clones only surviving borrowed nodes and added nodes. The existing preflight keeps its original diagnostic and application order. This removes the redundant copy of a modified worksheet subtree at each ancestor level on an XLSX sparse edit. The staging and final child list still run synchronously.

The current-source apply-body harness with instrumented nodes reduced the measured edit from six input clones to four, with no clone of the replaced or removed original. An independently edited and reopened OpenPyXL workbook matched its output order and values. The XML public application regression covers equivalent mixed original and destination positions with real nodes. The regression still needs native execution. Repo limits and diff checks passed. The reusable input is [audit-xml-child-apply.py](audit-xml-child-apply.py). Office replay provenance now also requires the shared XML diff source.

## XML document field application

The XML applier validates proposed declaration, prolog, doctype and epilog together before changing any document fields. It validates the root edit against the original node first, preserving refusal order. It updates only the fields addressed by the diff. A boundary edit preserves the existing worksheet root allocation, and a root edit avoids a document-wide clone before preparing its result.

A current-source harness exercised the actual field application and boundary validation with lightweight nodes and a clone counter. It passed unchanged root ownership, transactional refusal with a conflicting DOCTYPE, root-kind error precedence and explicit root clearing. The native regression uses real XML nodes and checks untouched root identity after a successful prolog edit and exact rollback after an invalid edit. That regression still needs native execution. Repo limits, diff checks and the Office receipt harness passed. The runnable input is [audit-xml-boundary-apply.py](audit-xml-boundary-apply.py). Office provenance now includes the shared XML boundary validator. Root edit preparation remains synchronous.

The shared XML boundary harness now compiles the live borrowed staging helper as well as the in-place applier. It verified that staging a cleared root leaves the original root intact, makes no redundant original-root clone, and returns the same rejection as in-place apply when the proposed DOCTYPE is invalid. The generic list-delta, XML diff and XLSX diff sources are already required by the Office publication provenance check. Full native and browser coverage remains pending.

## Borrowed XML undo preparation

XLSX row patches now build XML inverses from the borrowed original document. The shared XML inverse copies only what the inverse must restore and removes the preliminary whole-document clone. The ordinary XML diff inverse uses the same helper.

The current-source boundary harness verified that a boundary edit's inverse makes no root copy, a root replacement inverse copies the original root once, and applying that inverse restores it. It also reran the staging and refusal cases. The registered XLSX transaction law now checks undo after two ordered edits to one part. The native law remains unrun. Repo limits reported zero overages and an XLSX base-model count of 3,998 active lines.

# XLSX Spreadsheet Readiness

## Import, editing, export, and reopen

The Hub exposes mounted Base, Strict, and Transitional editors and viewers. The standalone development route binds those profiles to the XLSX format catalog. The repository route gate originally treated the standalone check as an unowned script because it declared no test runner. The existing independent TOML and AST checks now run as a registered Bun test.

The editor path supports live cell edits, formulas and arrays, clipboard, worksheet lifecycle, and operation progress and cancellation. The existing bilingual browser journeys cover file import, worksheet editing, recalculation, undo, natural file export, and reopen. Earlier results are recorded in [the previous end-to-end report](codex-xlsx-end-to-end.md). Those runs used previous builds.

## Clipboard

The TSV parser discarded every unquoted carriage return. Text using CR as a record delimiter merged neighboring rows and could shift values and formulas into the wrong cells. The parser now accepts CR, LF, and CRLF, and retains carriage returns within quoted fields. It applies the existing 16,384-cell clipboard capacity while parsing. The language-independent cases cover mixed delimiters, a quoted carriage return, trailing CR, and the capacity boundary. The native paste/export fixture uses mixed delimiters and checks the resulting workbook through Calamine. The browser clipboard journey now checks the second row in the exported workbook as well as in the grid.

[The parser oracle](clipboard-records-oracle.py) compares the actual Rust parser against Python's CSV library. The merged rows and late capacity rejection both failed their new regressions before the corresponding fixes. All 10 TSV fixtures and the capacity check passed after the changes. The full native clipboard suite passed all 27 tests, including the Calamine paste and export comparison. Bun parsed the browser journey.

Copy and cut now require the picked cells to fill one rectangle. The editor previously inferred the bounding rectangle of a disjoint selection, which could copy or clear cells the user had never selected. The regression includes a repeated cell ID and checks that the intervening cell survives export unchanged. Clipboard packets carry values and formula text. Portable cell style transfer remains open.

## Calculation

The scalar engine now evaluates MEDIAN and refreshes dependent formula caches after cell and defined-name changes. Supported scalar results in a legacy array formula fill the referenced rectangle. Native Cargo passed all 31 calculation tests. LibreOffice matches the median vectors and the scalar array cache independently. [Median verification](calculation-median-report.md) [Array oracle](calculation-array-oracle.py)

The calculation engine now supports independently verified COUNTIF and COUNTIFS criteria, including comparisons, wildcard text, shifted ranges and full-column blank counts. Earlier mixed-type oracle disagreement still limits the qualified coercion cases. [Conditional count evidence](countif-calculation.md) [Mixed-type oracle diagnosis](countif-oracle-diagnosis.md)

The mounted array-edit test now opens an independently authored workbook with an existing array and checks exported cached values with Calamine. Editing the array to a supported scalar expression produced all three cached values. Editing it to an unsupported expression requested calculation on load. The natural XLSX reopen and in-memory undo and redo succeeded. Replaying the mounted history into a new app failed with a retained-work grant refusal.

LARGE and SMALL now share a rank selector for numeric scalars and single-sheet ranges. The fixture reproduced the missing cache before the change. All 33 native calculation tests and both formula-cache integration tests passed after implementation. LibreOffice matched both the rank fixture and the rank edit's full expected value sequence. Openpyxl independently verified the exported workbook caches for the unrelated edit, dependency edit, rank edit, and manual calculation scenarios. The browser journey uses the same rank inputs. Ambiguous scalar coercions and three-dimensional ranges still leave their result uncomputed. [Rank calculation proof](calculation-rank-report.md)

## Large sheets and interoperability

The viewer and editor share a worksheet projection that retains cell values for the admitted viewport. The editor keeps its existing margin and revision tokens. The sparse grid fixture now reaches `XFD1048576` while exercising editing of a visible vacant cell. Openpyxl independently confirmed the extent of the same sparse workbook. All 25 native Base editor and viewer unit tests passed, including the 10,000-cell viewport projection and Calamine comparisons. The latest projection validates offscreen values without expanding their shared formulas. It still resolves any offscreen master needed by a visible formula. All 34 model tests passed, including the new malformed-offscreen and shared-master regression with Calamine. The six shared-formula tests passed under the dedicated package after removing their duplicate inclusion in the model suite. Worksheet traversal and shared formula and string preparation still scale with worksheet data. Value validation is sheet-wide. Import validates packages, but editable snapshots do not carry a reusable validation proof. Shared formulas also need their master even when it lies outside the visible range. The path to bounded scrolling work is a worksheet index tied to its exact edit revision, with sheet-scoped extent, positioned cells and shared masters. The viewport should reuse that index across renders and invalidate or update it when its worksheet changes. [Viewer projection verification](codex-viewer-window-projection.md) [Worksheet index research](viewport-index-research.md)

Copy and cut use the same bounded worksheet projection as the grid to collect selected cells. Clipboard writes still plan edits one cell at a time. Each step can project the workbook again, so bulk paste and cut need a bounded batch mutation path before making a large-paste performance claim.

The Strict profile checker covers workbook root and relationship namespaces, the conformance attribute, VML content types, and worksheet content-type diagnostics. Full validation of worksheet XML against the ECMA schema remains unverified.

## Test evidence

The repository runner passed 17 tests across the workbook, SQLite, Hub package, and Hub sheet-order suites on source snapshot `ff6311ece845`. The same invocation rejected the old standalone route script before its conversion. The registered route test passed separately on snapshot `15b919c4dabe`, and the repository runner confirmed its inputs still matched the live tree. The repository Rust runner could not admit clipboard and viewer tests because the installed repo contract differed from the checkout and its Cargo tool registry was refused. The native fallback ran the clipboard, calculation, and window suites on macOS. The updated browser journey remains open. Fleet submissions for native clipboard tests refused both Windows and Linux because neither platform had a ready checkout. The macOS fleet workers declined the new model suite for lack of headroom, so it ran locally.

## Mounted Store verification

The fixture now uses registered command ingress for app-owned commands and reserved actions for history and cancellation. Seventeen of 21 mounted-store tests passed. Four require runtime work.

- Array creation completed without sending cancellable progress to the mounted activity. The specialized retained worker passes isolated tests. Connecting it through the app registration reached progress, then remained in the worker phase without a terminal result. That attempted connection was reverted. [Retained worker diagnosis](calculation-mounted-diagnosis.md)
- Relationship publication and calculation properties publication exceeded the retained work grant during Store preparation. The failure reproduced after the fixture was updated to renew its original host turn before each preparation and close step. The scoped rerun identified the structural semantic parent and a two-item receipt for each refusal. [Retained grant diagnosis](xlsx-retained-grant-diagnosis.md)
- Mounted array history replay exceeded its retained work grant while accounting for three copied items and three copied bytes. Natural workbook export and reopen passed before the replay failure. The calculation close path previously combined three one-byte layer transitions under a single grant. The dispatcher and calculation resident now admit the child transition and their own transition separately. In the rerun, archive replay moved past the three-item close refusal and reached a separate one-item preparation limit, reported as `history.operation.preparation-exceeds-grant`.

Native workbook I/O passed all 19 tests. The latest clipboard build passed all 27 tests. The same build passed both formula-cache integration tests and one test each for grid picks and window-model scope.

## Browser verification

The latest browser clipboard journey passed Bun parsing. The playground first failed on Rust build storage. Repository cache maintenance recovered space and reattached the products cache. Launching the existing build then required missing source attestations. Activation through the repository runner failed because the managed workflow required an exact workspace source binding.

A fresh playground source-cut build reached XLSX source admission and rejected the model crate at 4,018 active lines against the 4,000-line boundary. Sharing the bounded projection with clipboard selection removed the duplicate worksheet projection. A local run of the repository's Rust source analyzer counted 3,996 active lines after removing the duplicate projection and 4,000 with the final offscreen optimization. A subsequent managed browser build passed source selection and reached compilation. Scoped Cargo cache collection reclaimed 1.3 GiB by removing 25 idle incremental sessions while preserving the active compiler lanes.

The managed build finished compiling the plugin descriptor. Its two final browser components made no progress for over seven minutes while the scheduler waited for a 2,426 MB growth grant. The controller reported a host maximum near 2,387 MB for that request and no fleet slot able to handle a component final. After stopping that stalled run, a one-job local source-cut retry was started.

The local serial retry failed with ENOSPC in the plugin descriptor build. Scoped Cargo cache collection reclaimed 19.8 GiB from idle incremental sessions and preserved the active compiler lanes. The next source-cut build uses two compiler jobs and disables incremental compilation. It is still compiling plugin descriptor dependencies. The browser test runner is waiting for its local endpoint before running the formula-cache and bilingual clipboard journeys. The playground did not serve HTML during verification, so the latest English and German browser journeys remain open.

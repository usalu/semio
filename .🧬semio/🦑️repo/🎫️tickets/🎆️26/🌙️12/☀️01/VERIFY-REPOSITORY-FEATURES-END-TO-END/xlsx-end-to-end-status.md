# XLSX End-to-End Status

The base, Strict and Transitional editors expose a command-palette entry for creating an array-formula group in a vacant rectangle. Canonical mutation validation checks the current worksheet revision, existing arrays, merged regions and physically occupied cells. The replay distinguishes newly created arrays, existing arrays with supported arithmetic, and existing arrays whose unsupported formula must invalidate the complete cache. Registered tests also cover refusal and exact undo.

Independent checks passed for the array command transport, array formula text and range, coherent cached values, and Strict and Transitional package schemas. Three worksheet-removal fixtures passed Strict ECMA validation and reopened with the expected sheet order in Calamine. The counterpart Transitional fixtures passed OpenPyXL and XML checks. Source-level retained-work cursors have independent bounded-turn tests. Compilation and publication remain necessary for product-level evidence.

- [Array contract and verification](xlsx-array-contract.md)
- [Array creation and retained authority](xlsx-array-creation-audit.md)
- [Paired third-party creation oracle](xlsx-array-create-paired-oracle.md)
- [Worksheet removal metadata](xlsx-sheet-removal-metadata.md)

## Live Gates

- The native `model_laws` and `array_creation_laws` suites passed all 39 tests on sealed source snapshot `21ed4e546991`. [Native regression evidence](xlsx-native-model-regressions.md)
- The lean prototype Office component linked. Its descriptor rejected the shared table action `create-array-formula` as unclassified, and the managed wrapper exited 1 before publication. Publication and the 17 Strict and Transitional browser selections remain pending. [Office build](office-final-memory-seam-audit.md) · [Browser replay](xlsx-browser-replay-readiness.md)
- The latest authenticated Hub run exited at graph owner admission. The registered matrix provisions a private credential and shell, then checks the edited and reopened workbook against a distinct sentinel. The independent ZIP comparison passed. The full authenticated matrix still lacks a result. [Hub route audit](xlsx-hub-route-audit.md) · [Admission estimate](xlsx-hub-admission-estimate-audit.md)

Full progress and cancellation for array authoring remain open. The worksheet identity cursor now performs bounded relationship normalization in addition to lookup and revision hashing. Its caller supplies retained path storage. [Worksheet path verification](xlsx-opc-target-cursor.md) Array candidate discovery now advances through physical XML, explicit coordinate parsing and range validation. Array creation reuses that scan for vacancy and checks merged ranges in bounded steps. The array-creation forward diff now inserts its anchor sparsely. Worksheet mutation preparation, typed inverse construction and Store publication still need retained execution. [Array discovery verification](xlsx-array-discovery-cancellation.md) A parity caveat for malformed `sheetData` is recorded in the creation audit.

The owned Trees poster capture was canceled after host accounting measured approximately 9.65 GB for its process tree. Both the Office and Hub requests entered live graph inventory after it exited. The exact authored poster remains outstanding. [Teaching render verification](teaching-render-entry-verification.md)

The recalculation planner now discovers affected arrays without an extra scalar evaluation pass, reuses the workbook projection if no array cache writes occurred, and transfers owned snapshots and mutation data. Current-source isolated Rust checks and the nine independent array cases passed. The managed snapshots predate this change. [Recalculation verification](xlsx-recalculation-work.md)

The synchronous worksheet address wrapper again includes the canonical shared-string revision suffix and retains existing missing-target and unbound-prefix errors. Focused extracted-source checks passed. The retained cursor validates the type, parses the shared-string index, selects the table entry and hashes its suffix. Actor ownership and paged mutation publication remain open. [Shared-string verification](xlsx-opc-target-cursor.md) [Worksheet address verification](xlsx-array-creation-audit.md)

Native clipboard packets now carry array bounds and expressions. Paste relocates the formula as a complete group into vacant cells. Source selections that cut through a group return a localized refusal. Isolated planner and fault routing checks passed, and the proposed browser oracle rejects an ordinary formula with matching cached values. The native integration test and actual browser copy and paste still await a fresh build. [Clipboard verification](xlsx-array-clipboard-fidelity.md)

# XLSX Mutation Scenario Coverage

The repository case gate exposed duplicated IDs for two array-anchor placements and no paired mutate and inverse scenarios for nine declared kinds. The missing kinds are numeric cell batches, relationship set and remove, content-type set and remove, calculation properties, whole-array scalar replacement, array formula update, and shared-formula restoration.

The new-row and existing-row array-anchor specimens retain distinct expected result revisions and now use separate scenario IDs and registered handlers. The subject adapter also forwards the original workbook and operation to the result projector. Python Expat independently reproduced the before and after revision bytes for both placements.

The native tests already cover several missing mutations, and the independent oracle has forward and inverse implementations for relationship and content-type operations, calculation properties, and array update and replacement. The repository-case adapter still needs scenario-specific fixtures and independent projections for this coverage. The numeric batch and shared-formula restoration cases need reference operations of their own.

## Exhaustive case contract

All 21 registered mutation kinds have distinct forward and inverse cases, including separately named existing-anchor and vacant-anchor cases. The case-contract gate passed. The exhaustive host run admitted zero cases because the managed compiler image had 4.3–4.4 GiB free against an 8 GiB admission floor. The native shared-formula wire case passed with an independently authored OpenPyXL witness and a Calamine grid comparison.

Both generated Rust hosts ran all 46 exhaustive scenarios through the native fallback. The subject and the independent Calamine, rust_xlsxwriter, Quick-XML and authored-workbook projections matched exactly in all 46. The XLSX independent oracle suite passed 34 cases. The native formula and mutation suites passed 16 and 26 cases after exact sheet restoration was fixed. LibreOffice reproduced the moved and renamed array values and the missing-sheet reference error across the anchor, follower, and separate dependent formula.

The managed exhaustive runner later completed every oracle and subject phase with 96 passes and parity in all 48 scenarios, including both vacant batch operations. The two roles' native file projections also compared exactly point for point. The occupied literal replacement has since added its own two directions to the scenario contract. The 50-scenario run is in progress.

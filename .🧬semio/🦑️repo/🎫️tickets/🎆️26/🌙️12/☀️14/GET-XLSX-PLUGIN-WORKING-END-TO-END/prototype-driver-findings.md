# Prototype Driver Findings

The driver now passes the held prototype selection to stage admission when the linked package is the alternate package. Both target inventory and per-component stage dispatch use that identity.

The focused driver suite passed 18 tests. The prototype completion test fails because the reader does not export the expected `withPreparedPrototypeProjectionV1` API. The prepared model and selection tests initially failed in source admission and schema validation; those areas are being handled separately.

The remaining build path requires consistent prototype plan substitution in the playground preparation batch, held proof declarations, and subset plan projection. `substitutePrototypePlanV1` and the scoped playground selection exist but are not yet connected. The batch and proof must use identical package selections and preserve nonselected plugin subsets.

The prepared playground batch and held proof now substitute the selected alternate consistently, including selected subsets, and resolve its declaration from the captured contribution. The driver admits alternate targets and publishes their completion even when the overall build includes other packages; completion still verifies the selected plugin's singleton plan. Selection tests and exact replay tests passed. The driver suite passed 18 tests. The fresh-order fixture now advances to an existing missing product-scope test binding; the retained Cargo fixture advances to a missing renderer fixture file. The broader prepared test fixture fails its schema check before exercising orchestration.

The authored Cargo profile policy now lists the XLSX alternate in the prototype lean component set, matching its production owner. The profile, driver and exact replay suites passed together (22 tests). A fleet snapshot reported seven free workers; the local host was refusing work for headroom.

Prepared orchestration fixtures now follow the current product and boot lifecycle. The standalone XLSX test checks alternate package selection in the preparation batch; the integrated `s --source-cut=xlsx` scope is declared and selects `stdio-office`. Parser/resume, orchestration, fresh ordering, and exact replay tests passed together (15 tests, 540 assertions). The generic retained-cut fixture now uses the renderer-independent sourcing route and passes (1 test, 6 assertions).

# Static-local publication fixture

The two static-local tests supplied `staticLocalFixture.budgetBytes`, but static-local.json omitted it. Ajv reported required budgetBytes missing; the publication validator likewise rejected the declaration. Preserving the shared fixture budget instead revealed it is 100000 bytes, below the static-local test publications of 141525 and 148269 bytes. The neutral static-local fixture now explicitly declares 1048576 bytes. No production schema, budget rule or publisher changed.

Full Bun site suite with SEMIO_TICKET_DIR set to this ticket generated directory: 20261227T113550244Z-73236-ief75g, both static-local publication and promotion tests pass, 40 passed / 1 failed. The remaining independent build-site test fails because distributionGraphEngineSelectionV1 is missing from the distribution engines module.

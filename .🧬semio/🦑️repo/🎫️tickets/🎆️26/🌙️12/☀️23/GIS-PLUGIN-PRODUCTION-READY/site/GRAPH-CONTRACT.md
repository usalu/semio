# Graph omission contract

Plan: carry the contribution boolean through parser, graph producer selection, staged artifact inputs and raster Vite. Verify default retention, explicit omission, undeclared rosters, GIS and raster using the existing JSON fixture and SQLite oracle.

Evidence: the captured distribution suite passed GIS and failed four shared cases because producer selection filtered by roster while artifact inputs retained Graph; raster alone hardcoded its omission in Vite.

Implementation: `omitUndeclaredGraph` is a closed boolean on DevContribution; raster authors it and passes it to Vite. BuildScript supplies it to distribution artifact inputs; graph inference supplies it to engine producer selection, which now uses `omittedEnginesV1`. No roster retains all engines; a scoped roster retains Graph unless explicitly opted in. GIS continues to declare surface and graph.

Verification: fixture cases cover false and true for an explicit roster without Graph, and true with no roster; SQLite independently computes Graph retention. The test also checks the actual raster contribution and site against schema, parser, producers, inputs and Vite. The focused `repo test-file` is waiting for capacity; blocker g1-m07-962 records the delay.

Live lightweight validation passed: `repo tools exec --light bun -- test ./…/🚚️distribution/🧩️engines/🧪️tests/🟦️.ts`, run `20261228T044207552Z-3216-5na7y3`, 10 tests and 185 assertions, including GIS and raster. The managed `repo test-file` wrapper remains pending.

The managed `repo/test_file` MCP call timed out after 300 seconds without returning a run ID; process state is unknown. The live lightweight result above covers the final test source.

# Saturated raster retry tests

Two native tests were added to Draw's mounted unit suite for the requested `take_raster_preparation_retry(instance)` API. They publish an actual baseline from the existing neutral image fixture, then mark otherwise-free registry shells as retiring to model bounded shell exhaustion without allocating hundreds of jobs. The first requires no retry while full, one retry after a shell is unmasked, no duplicate retry, and successful actual `prepare_asset_quality`/install/drive/cleanup. The second requires no stale retry after clearing the requested selection, closing the instance, or attempting a different base revision while no shell is available. The retiring mask is restored before normal cleanup.

This is a test-only change; production retry and its scheduling hook are owned separately. Tree-sitter parsed the unit file (`20261230T083223922Z-39931-n69ar2`). The new tests were not compiled or executed, and the fixture simulates unavailable slots rather than retiring 255 real scene owners. No compiler, native or browser job was launched.

The test also asserts the passive `raster_preparation_retry_ready(instance)` gate while full, after a shell is released, after consuming the retry, and after each cleared/closed/stale case. The updated test source passed syntax parsing (`20261230T083314036Z-18676-snvlxc`); native execution remains pending.

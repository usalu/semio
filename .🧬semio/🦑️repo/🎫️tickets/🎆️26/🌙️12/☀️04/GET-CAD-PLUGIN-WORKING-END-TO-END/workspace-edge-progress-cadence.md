# Workspace Edge Progress Cadence

The dependency workspace-edge scan published one progress record per 64 work units. It now reuses the ownership-walk 200 ms progress cadence, publishing the first observed count and the final changed count. The existing per-64-work continuation yield, checkpoints, path validation and capacity limits are unchanged. The cumulative per-scope retry accumulator still sees every sampled count and the final count.

A neutral cadence fixture and independent SQLite recursive oracle passed; a 1,000-batch synthetic run emitted at most seven reports including the final count. The focused real descriptor scan test passed with SQLite cumulative count checks and verified all six expected continuation yields across its four scans. Direct Bun results: cadence 2 tests/7 assertions; descriptor integration 1 test/7 assertions. No managed heavy run was started.

# Soft Reclaim Canary

The soft reclaim sums the five collector reports and kicks only when that total is positive. The reports estimate allocated blocks attributed to removed files; dry runs report planned removals. Host free space remains the authority for outcome and cooldown. A zero total does not attest whether unrelated earlier operations left APFS trim pending. Independent hard-pressure and ENOSPC recovery paths are unchanged.

The neutral fixture and SQLite oracle were red on the previous unconditional kick and green after the change, including host free space unchanged, cancellation, and a real isolated collector removal. The full auto-reclaim suite passed 18 tests (182 assertions); the existing ENOSPC retry test passed (15 assertions). No active launches or live cache files were touched.

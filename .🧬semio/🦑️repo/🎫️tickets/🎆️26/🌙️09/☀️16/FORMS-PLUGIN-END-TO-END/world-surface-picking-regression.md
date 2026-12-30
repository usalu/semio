# World surface picking regression

The broader managed Bun run `20261227T142330345Z-38166-83gvvg` exposed stale surface test calls and a production bug. The neutral fixture and independent Three raycaster already required provisional objects to be ignored. The test now supplies the current ray origin and direction to the triangle intersection helper and compares hit distance with Three. It then reproduced just the provisional hit (`20261227T142452383Z-41285-nzayyg`).

The shared surface raycaster now excludes provisional instances using the existing scene record flag, matching the World instance renderer and selection contract. The two surface suites and the component eligibility suite passed 12 tests and 60 assertions in `20261227T142502657Z-41729-0blhol`.

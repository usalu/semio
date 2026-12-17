# Raster JS Tests 2026-12-15

## Targets
The raster-js project (`✏️s/🔌️plugins/🖨️raster/📦️packages/🟦️typescript/📋️project.json`) defines three targets, all running `📜️script.ts test` which calls `runTestScript` in `✏️s/🔌️plugins/🖨️raster/🧪️tests/🔬️typescript-package-commands/🟦️.ts` (spawns `bun test <absolute files>`):

- `test`: 20 raster CASES plus 3 renderer cases, deduplicated to 23 files.
- `test-renderer-contract`: the 3 renderer cases (Paint2dHost editing tests, raster config unit tests, mask-selection oracle).
- `canonical-architecture`: identical command to `test-renderer-contract` (`test renderer-contract`); there is no separate checker script.

## Commands
Run directly with `repo tools exec bun -- test <absolute paths>`; the path lists are in `🗑️generated/raster-js-cases-abs.txt` and `🗑️generated/raster-js-renderer-abs.txt`, produced by `raster-js-list-cases.mjs`. Bun requires absolute or `./` paths. No jsdom preload was needed; no DOM failures occurred.

## Results
| Target | Files | Pass | Fail |
| --- | --- | --- | --- |
| test | 23 | 258 | 0 |
| test-renderer-contract | 3 | 114 | 0 |
| canonical-architecture | 3 (same command) | 114 | 0 |

Logs: `🗑️generated/raster-js-test-all.log`, `🗑️generated/raster-js-test-renderer-contract.log`.

## Fixes and files changed
None needed. Only added `raster-js-list-cases.mjs` (case lister) in this ticket folder.

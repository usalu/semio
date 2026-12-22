# GIS light (non-Rust) test sweep, 2026-12-21

Runner: `mcp__repo__test_file`, `language: "en"`. Read-only audit, no source files edited, no git state changed.

## Discovery

Searched with `find` for `*.test.ts`, `*.test.mjs`, `*.test.mts` in:

- `✏️s/🔌️plugins/🌍️gis`: 9 files
- `🌎️hub/🧩️compositions/🌍️gis`: 2 files
- `✏️s/🧑‍💻dev/🎭️variants/🌍️gis`: 0 files (directory exists, no test files)
- `🌎️hub/🧪️tests` directories whose names contain `gis`: 0 directories found

Total: 11 test files.

## Results

| Metric | Count |
|---|---|
| Files run | 11 |
| Files passed | 11 |
| Files failed | 0 |
| Test cases passed | 15 (see note) |
| Test cases failed | 0 |
| Not run | 0 |
| Skipped | 0 |

Note on case counts: the runner reported per-file `pass` values of 2, 2, 3, 1, 1 (batch 1, 5 files, `passed: 5`) and 1, 1, 1, 1, 1, 1 (batch 2, 6 files, `passed: 6`). Case total = 2+2+3+1+1 + 1+1+1+1+1+1 = 15.

### Passed files

Batch 1:
1. `🌎️hub/🧩️compositions/🌍️gis/🧪️tests/🧱️io-boundary/nontext-routes.test.ts`
2. `🌎️hub/🧩️compositions/🌍️gis/🧪️tests/🧱️io-boundary/text-export.test.ts`
3. `🌎️hub/🧩️compositions/🌍️gis/🧪️tests/🌉️component-cold-map-patch/🛂️admission/🧪️.test.ts`
4. `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🧪️tests/🔍️position-details/🟦️.test.ts`
5. `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🧪️tests/👁️cold-replay-owner/🟦️.test.ts` (runner note: `ranHere: infrastructure: this replica has published no cut yet`; status still `passed`)

Batch 2:
6. `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🧪️tests/🧫️fixtures/cold-replay-owner.test.ts`
7. `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🧪️tests/🧫️fixtures/map-test-routing.test.ts`
8. `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🧪️tests/🧭️map-test-routing/🟦️.test.ts`
9. `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/💡️inference/🧪️tests/🪞️preview/🟦️.test.ts`
10. `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🧬️history-edits/🟦️.test.ts`
11. `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🏔️elevation/🟦️.test.ts`

### Failing files

None.

## Run history (for the record)

- First attempt, full 11-file batch: exited 1 after about 544 s with no per-file results. The run stalled in the capacity queue waiting for tooling memory (the 16 GB Mac was shared with other workers: graph-service, a dev playground, a serve process). It then failed with "The tooling publication did not get 2048 MB in 300 s and is deferred." Run record: `/Users/ueli/Documents/semio/.cache/f/runs/20261221T185516480Z-26231-dvypg5/` (`run.json`, `output.log`).
- Second attempt, files 1 to 5: all passed (about 3 to 9 min waiting for memory before execution).
- Third attempt, files 6 to 11: all passed.

No test failure occurred in any attempt. The only failure was the tooling memory stall in the first attempt.

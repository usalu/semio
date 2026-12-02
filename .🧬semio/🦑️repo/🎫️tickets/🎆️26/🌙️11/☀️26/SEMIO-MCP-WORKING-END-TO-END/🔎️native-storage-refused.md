# Native build storage refused (stdio component, prototype-00)

## Verdict

Three independent defects stacked up; each alone would have admitted or recovered the build.

1. Why growth was refused ("no image grow is available here", not host-reserve)
   - `admitPassStorageV1` only grows through `ports.grow` (`options.growStorage`). Nothing ever sets `growStorage` (declared in `component-pass/🟦️.ts`, never passed by `driver-stages`). The image is also attached by the pass's own lane lease, so an in-process grow is impossible by design.
   - The only recovery was an outer retry (`NativeBuildStorageShortfallV1` -> `recoverRepositoryRustPassStorageV1` -> `growElasticImageInPlaceV1`) hard-coded in `playground` for `facet === "browser" && mode === "prototype"`. The stdio component run never went through it.
   - Even there it would have failed: `growElasticImageInPlaceV1` returns false when `target + 1 MiB > elastic.rust.maximumBytes`, and that maximum was 32 GiB while the image is already 40 GiB (`image.json`: filesystemBytes 42948624384).
   - Host reserve was not the cause: 77 GiB free less (229 MiB short + 64 MiB initial) is above the 72 GiB `growHostReserveBytes`.
2. Prediction (28223 MiB for about 1100 units, 25.6 MiB per unit) was inflated.
   - Unmeasured units took the 0.95 quantile of every recorded unit of their kind (`componentBatchesV1`). A pool with a heavy tail (few huge crates, many tiny ones) puts that quantile at the big crates, and the estimate is then multiplied across the whole closure. The note build measured 9.8 GB for 923 units (about 10.6 MiB per unit). The documented library bound is 16 MiB.
   - A sum of many independent units tracks their typical size, so the median is the right pool statistic. A unit's own recorded rows keep the 0.95 quantile.
3. The gate refused for 229 MiB (needed 30271, 30042 remain) with 77 GiB free on the host.

## Fix

- `component-pass/🧬️schema/🔣️.json`: new `Policy.unitFootprintPoolQuantile` = 0.5. `UnitFootprintPolicyV1.poolQuantile` is read by `componentBatchesV1` (both callers pass the policy value).
- `🔣️policy.json` (storage budget): `elastic.rust.maximumBytes` 32 GiB -> 64 GiB (the image is 40 GiB, partition capacity 96 GiB).
- `driver-stages/🟦️.ts` `buildComponentClosureV1`: on `NativeBuildStorageShortfallV1` it grows the idle Rust image in place (`recoverRepositoryRustPassStorageV1`, under the exclusive non-waiting lease, host reserve honored) and reruns once, for every caller. The browser/prototype special case in `playground/🟦️.ts` is removed (one owner, no duplicate).

## Tests

- `component-pass/💾️storage-gate/🧪️tests/🟦️.ts` (15 pass): the scenario (needs 30271 MiB, 30042 remain, host 77 GiB free) is admitted by growing 229 MiB; a host with only 72 GiB free is refused with host-reserve; median vs p95 estimate on a heavy-tailed pool (615 - 95 + 8 vs + 400 bytes); rust elastic maximum holds the image.
- Language-agnostic case: `component-pass/💾️storage-gate/🧪️tests/🧫️fixtures/🔣️.json` (`stdioComponent`, `hostTight`, `poolEstimate`), checked against the independent Python model `🐍️oracle/🐍️.py` (new `admit` and `estimate` laws).
- `component-pass/🧪️tests/🧫️fixtures/🔣️.json` batches vector updated (`poolQuantile` 0.5; 620 -> 615, 570 -> 565); `component-pass/🧪️tests/🟦️.ts` "component batches" passes.
- Not run: a real `repo run` build (forbidden); the wider budget test directory fails in a mixed bun run on an unrelated test-envelope check (`process.testing.birth-single`), not on these changes.

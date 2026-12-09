# Journeys: SEMIO_PLUGIN_CATALOG not set

## Cause
`runtimeCatalogBuildInventoryV1()` (via `stagedComponentFacts`) now requires `SEMIO_PLUGIN_CATALOG`
(`requiredRuntimeCatalogProjectionRootV1`, catalog-view). `repo journeys` runs `ActivationScript` in-process
and never set the variable. Other callers already did: time-travel adopted the catalog (its own
`adoptTimeTravelCatalogV1`: env, else the publication manifest `✏️s/🧑‍💻dev/🧩️catalog/📣️publication/🔣️.json`
-> `outputRoot`), `repo run` launchers pass `--catalog`. The journeys path had no equivalent.

## Fix (right layer, no silent fallback)
- Catalog owner `🔌️plugin/📇️registry/📖️catalog-view/🟦️.ts`: new generic `publishedCatalogProjectionRootV1` and
  `adoptCatalogProjectionRootV1` (moved from the time-travel boot module, which was the only owner).
- Time-travel boot module, its runner and its tests now use those; the time-travel-specific copies are removed.
- Journeys runner `🧪️testing/🧭️journeys/🏃️execution/🟦️.ts`: `adoptJourneyCatalogV1(repoRoot)` runs first in
  `JourneysScript.run`: adopts the env/published root into `process.env` (inherited by rebuild, serve and
  test-file children) and then calls `requiredRuntimeCatalogProjectionRootV1()`, which refuses in English and
  German when no generated catalog exists.

## Tests
Added to `🧪️testing/🧭️journeys/🧪️tests/🟦️.ts` (published catalog adopted into env; explicit root wins and is
absolute; missing catalog refuses en+de). Results with repo bun:
- journeys tests: 18 pass, 0 fail.
- time-travel boot tests (with SEMIO_PLUGIN_CATALOG set to the generated catalog): 42 pass, 0 fail.
- `repo test-file` was starved by host memory gating, so bun was used directly.

## Journey r20
See the result appended below.

### r20 result: exit 1, new cause outside the journeys/activation path
The run never reached `generation3d: rebuilding ...`; the catalog error did not recur. The Nx run failed in the
execution phase with:

`NX The cache owner of repository partition nx failed on an earlier operation: Complete selected Native descriptor
inventory required {... "stderrPreview":"lsof: WARNING: can't stat() nfs file system /Volumes/semio-store ..."}`

The cache descriptor guard (`🔨️modules/🏃️process/📦️artifacts/💾️cache/📂️descriptors/🟦️.ts`, line 17) deliberately
refuses any non-empty lsof stderr as incomplete output. A stale NFS mount `/Volumes/semio-store` on this Mac makes
`lsof` warn, so the Nx cache partition closes and every later operation is refused. This is host state, not
journeys code; relaxing the guard would weaken a safety check, so it was not changed. Next step: unmount or
remove the stale `/Volumes/semio-store` mount (needs the user), then rerun the r20 command.
Log: `🗑️generated/journeys-mount-r20.1.log` (line ~3068).

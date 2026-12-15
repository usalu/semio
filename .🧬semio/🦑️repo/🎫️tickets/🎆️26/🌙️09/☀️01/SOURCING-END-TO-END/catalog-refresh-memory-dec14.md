# Catalog refresh memory (2026-12-14)

## Measured before (fresh bun, no launch; `🗑️generated/catalog-memory-{probe,steps}.ts`)
- One `renderCatalogFiles` for the real publication (75 plugin crates, 158 playgrounds): peak RSS 1124-1234 MB, final 1294 MB after GC, 28-35 s (baseline 232 MB before imports, 428 MB after).
- Per step (RSS after GC): `discoverCatalogPackages` 3606 packages, 49.5 s, +300 MB (the largest step); plugin report 2 s; playground projection 2 s; component source registry 5.2 s, then called a second time for the same inputs; owner publications 0.5 s; 34 577 recorded observations +180 MB; the full second render +290 MB more.
- The receipt is 7.2 MB, 70 MB of observed text and bytes (largest 3.5 MB each); they are digested one at a time, not retained.
- The root's 3.4 GB is not reproduced here (a repeat probe of three renders in one process was stopped on the coordinator's request). The code shows the root pays the whole-workspace scan at least twice per launch (catalog refresh and `reactPlaygroundGeneratedArgumentsV1`), each time with a fresh view, plus the receipt replay; bun does not return the freed heap, so each pass stacks.

## Cause
Both in-process callers scanned the whole workspace (3606 packages, 13 854 directories listed) and only afterwards filtered to the publication package roots (`✏️s/🔌️plugins`, `🌎️hub/🧩️compositions`, about 300 packages). Most of the time, memory and the receipt rows were spent on trees the publication never includes. `generateComponentSourceRegistry` ran twice per render.

## Design (implemented)
- Schema-less pure rule `pathLeadsToRoots` in `🔭️repository-scan`: the catalog walk descends only into a root, below it or into an ancestor that leads to it (ancestors are still listed so an owner above a root keeps its identity). `scanRepo` takes `catalog.roots`; `discoverCatalogPackages` takes optional `roots` (only with a catalog view).
- `renderCatalogFiles` and `reactPlaygroundGeneratedArgumentsV1` pass `publicationPackageRootsV1(publication)`. Result is identical to filtering a whole scan (tested), the receipt records fewer directory listings.
- `generateComponentSourceRegistry` evaluated once per render and shared by `🗂️sources.json` and the module directories.

## Not done (open)
- Per-crate receipt reuse and a child process with its own `heavyPhases` grant. The scoped scan removes the dominant step; reuse per crate would need keyed observation partitions in `🧾️catalog-receipt` and is only worth it if the after-measurement stays above 1 GB.
- No catalog input was edited; no cargo run; no git writes.

## Tests
- New `📇️registry/🧪️tests/🔭️scoped-scan/🟦️.ts` (2 pass): the pure rule, and scoped scan equals the whole scan filtered to the roots on a temp tree while never listing the sibling owner.
- `🧪️tests/🔏️catalog-inputs` 6 pass. `📣️publication/🧪️tests` needs `SEMIO_TEST_ARTIFACT_DIR` and renders the real workspace: not run (heavy).

## Files
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔍️discovery/🔭️repository-scan/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔍️discovery/🧲️registry-catalog-projection/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📽️projection/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🧪️tests/🔭️scoped-scan/🟦️.ts`

## After
Not measured. The `repo capacity run --memory=3500` request queued for over 10 min (host spare 1.7 GB, load 5) and was cancelled. Expected: the 49 s / +300 MB whole-workspace scan drops to the ~300 package roots and the duplicate source registry goes; re-run `🗑️generated/catalog-memory-probe.ts` through capacity when the host has a grant, and compare with the 1124-1234 MB before value.

# 🔎️ Generate Cache Inputs

## Problem

`@semio-tech/s-dev-composition:generate` writes `✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/🦀️catalog.json`. It was `cache: true` with `inputs: ["sharedGlobals"]`. Nx therefore hashed only toolchain globals and the command. Any composition, plugin manifest, descriptor, schema or generator change (for example stdio becoming stdio plus stdio-text) hit the cache and restored the stale catalog. Nx also hashes only git-visible files, so glob inputs could not have covered the closure anyway.

## Findings

1. Only one target had a `sharedGlobals`-only input list: `generate` (python sweep of every `📋️project.json`).
2. Its two verifiers were affected the same way. `check-generated` and `verify-catalog` are `cache: true` with the implicit default inputs (project files only, no hub compositions), so a stale cached "pass" could outlive a source change.
3. The generator already records exactly what it read: `recordingCatalogViewV1` observations, persisted as `🤖️generated/🧾️receipt.json` (`kind`, `dir`, `text`, `bytes` answers), plus `catalogGeneratorDigestV1` over `CATALOG_GENERATOR_SOURCES_V1`. This is the schema-first closure. The fix reuses it instead of listing globs by hand.
4. Descriptor pair of `stdio-text` (`🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🔤️text/🧩️component/{🔣️.json,🛂️.descriptor.semio}`): in sync. `verifySemanticDescriptorPairBytesV1` decodes both, the JSON and pack forms agree, `pluginId=stdio-text`, `role=plugin`. Both mtimes are Dec 1 08:33:56 (written together by `describe`). No regeneration is needed; it is not the reason the catalog lacks the row.
5. Unrelated pair drift found on the way: the repo-wide `🧬️semantic-source-pairs` test fails with `writer: emitted descriptor JSON and pack forms disagree`. That plugin's pair needs `describe`; it is outside this task and was not touched.
6. `registryCatalogInputPaths` currently throws (`@semio-tech/framework-manifest/contributions-and-examples` is not schema-owned for the `🎮️playground/🔎️discovery` import). It was therefore not used as the closure source; it is also not publication-scoped. Worth a separate fix.

## Fix

- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🧾️catalog-receipt/🟦️.ts`: added `catalogInputsDigestV1` (generator digest, publication sources, current answer to every observation), `readCatalogReceiptV1`, and a shared `observationAnswer`; `catalogReceiptHoldsV1` and `catalogReceiptCurrentV1` now use them (same semantics).
- `…/📇️registry/📽️projection/🟦️.ts`: added `catalogObservationsV1` (receipt written by the present generator, else a read-only recording render with no writes) and `InputsScript`, which prints the digest.
- `✏️s/🧑‍💻dev/🧩️catalog/📣️publication/📜️script.ts`: registers `inputs`. Sources are `catalogBuildContributionV1(...).inputs` (the publication's own declared sources, so they cannot drift) plus the publication script and `🟦️.ts`.
- `✏️s/🧑‍💻dev/📋️project.json`: new named input `catalogClosure` = `sharedGlobals` + runtime `repo "✏️s/🧑‍💻dev/🧩️catalog/📣️publication/📜️script.ts" inputs`. Used by `generate` (replacing `sharedGlobals`), and by `check-generated` and `verify-catalog` (with `default`).

A runtime input is read from the filesystem, so ignored or generated files are covered too. After a regeneration the digest equals the receipt's recorded answers, so it is stable and the next run hits the cache. Without a receipt it renders in memory once.

## Tests

- `…/📇️registry/🧪️tests/🔏️catalog-inputs/🟦️.ts` (6 pass via `repo test-file`): stable sha256 for unchanged inputs; changing a contribution file, a descriptor, a publication source, adding a plugin beside an observed directory, or removing an observed file each change the hash.
- `✏️s/🧑‍💻dev/🧩️catalog/📣️publication/🧪️tests/🟦️.ts` (5 pass): guards that `catalogClosure` holds `sharedGlobals` plus the `inputs` runtime command, that `generate`, `check-generated` and `verify-catalog` use it, and that the script registers `inputs`.

## Not done

- `generate` was not run, and the `inputs` command was not executed against the live tree (the first call without a valid receipt renders in memory; the coordinator's `generate` run writes the receipt).
- `repo typecheck` was blocked waiting on another agent's broken edit (`🎫️hub.test.ts`); the changed files were exercised only through the two test files above.
- The residual limit of the receipt design remains: a path added below an unread directory deeper than four levels is only seen by a full render.

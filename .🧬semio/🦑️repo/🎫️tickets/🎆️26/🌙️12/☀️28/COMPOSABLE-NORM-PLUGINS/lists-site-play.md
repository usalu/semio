# 📋️ Norm plugin lists: play, norms site, dev

## Files changed
### 🏢️semio-tech/📕️norms
- `📇️catalog/🔣️.json`, `📋️project.json`: the six extension components replace the five old roots and manifests.
- `📜️release.ts`, `📇️catalog/🧪️tests/🟦️.test.ts`: filter is `startsWith("norm-")`; six components expected.
- `📇️catalog/🧪️tests/scope-render.json`, `scope-render.test.ts`, `🔐️binding.test.ts`: six roots.
- `📇️catalog/🧪️tests/🔐️binding.test.ts`: also writes `📇️catalog.json`, which the reader now reads (failed before for that reason, unrelated to the split).
- `📇️catalog/✍️refresh/🧪️tests/🔣️.json`, `🟦️.test.ts`: case `five` is now `six`.
- `📇️catalog/🌳️descriptor-view/🟦️.ts`: docstring says six.

### 🏢️semio-tech/🎡️play
- `📋️project.json`: component list and `--component` line; `serve-standards` and `prepare-standards-e2e` activate the six lanes din18599, iso16757, en1990, en1997, en1992, en1995.
- `README.md` (en, de): six lanes, six closures.
- `🔨️modules/🧪️e2e/📦️release/🛣️norm-routes/cohort.ts`: dead `id === "norm"` removed.
- `🔨️modules/🎯️selection/🧫️fixtures/🔣️.json`: shared example component is `norm-composition`, owner roots follow the real composition tree.
- `🧪️tests/🧪️playscopes/🧫️fixtures/🔣️.json`, `replay.json`; `🧪️tests/🕸️release-job-graph/🔣️.json`; `🧪️tests/🧪️playrelease/release-acceptance.json`, `release-acceptance.test.ts`.

### ✏️s/🧑‍💻dev
- `📖️stories/🎭️plugins/🧪️.story.tsx`: one export per plugin; `EXPORTED_STORIES` listed a `Norm` that had no export and no other norm entry, now lists the six.
- `🧩️catalog/🧪️tests/🧫️fixtures/🔣️.json`: installed targets.

`.storybook/**` and `.github/**`: nothing to change.

## Left alone
- Arbitrary example ids: `"norm"` in `core-layout.json`/`.test.ts`, `managed-browser.json`, `release-stamp.test.ts`, `📕️norms/🧪️tests/🟦️.ts` (unknown module and assembly fixtures), refresh case `one`/`duplicate`, `catalog-order.json`, `release-plan.json`, `hub-notices.test.ts`.
- `norm-checks` DOM ids, `NORM_ROUTE_IDS`, `norm-routes` task names: subject names, not plugin ids.
- `✏️s/🔌️plugins/📕️norm/...` paths, `bun.lock`, `package.json` workspaces, fixture-sweep, `✏️s/🧑‍💻dev/📕️norm`: that tree and the artifact crates did not move.
- Family lists (brand taglines, browser-acceptance variants, posters): families unchanged.
- `*.rs`, `Cargo.*`: out of scope.

## Generators
None completed. `✏️s/🧑‍💻dev/🧩️catalog/🤖️generated` (git-ignored) is stale: rows with plugin `norm` and old crate paths, and `🔌️plugins.json` holds only a partial catalog. `eurocode-ground` and `product-data` components have no descriptor (`🔣️.json`) yet, which needs a describe build (cargo, not allowed here). `repo run @semio-tech/s-dev-composition:preview-generated` queued for memory and the graph service; I stopped my own run. Nothing generated was edited by hand.
After describe: run `@semio-tech/s-dev-composition:generate`.

## Test results
`repo test-file` ran over 3 minutes without reaching the tests (memory queue), so plain bun/vitest was used.

| Test | Result |
|---|---|
| norms catalog, scope-render, binding, refresh | all pass except `📇️catalog/🧪️tests/🟦️.test.ts` (stale generated catalog) |
| norms release-plan, core-layout | pass (4) |
| play selection (vitest, Python oracle) | 28 pass; 20 cases, 0 mismatches |
| play release-acceptance | 14 pass, 1 fail |
| play release-job-graph | 3 pass, 6 fail |
| play playscopes (vitest) | 5 pass, 12 fail |

A separate script checked the playscopes fixtures, lanes and both component lists against the six `Cargo.toml` manifests: consistent.

## Real failures
1. Stale generated catalog: norms catalog test; playscopes (`Unknown runtime component norm` / `forms`); release-job-graph (`Unknown runtime component cad`). Re-run after generation; not verified that all pass then.
2. release-acceptance `Play links the React renderer`: unresolved `⌨️editor-input/menu.ts` and `history-shortcuts` in `🧰️framework` (someone's unfinished work there).
3. release-job-graph `every release job is a graph task...` fails on `font-assets`: not a norm list.
4. Not run: `🧩️catalog/🧪️tests/🧩️integration` (needs the new descriptors), typecheck.

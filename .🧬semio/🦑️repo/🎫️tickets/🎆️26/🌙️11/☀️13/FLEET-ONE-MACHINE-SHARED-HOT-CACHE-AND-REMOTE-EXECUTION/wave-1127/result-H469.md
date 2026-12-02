ready to land (stacked on H448a, lands AFTER stage-H448-a-registry-edit-checks): /Users/ueli/semio-wave-sp/1201/H469/stage (stage.json `after` set). Proven: Python oracle 4 cases / 6 scopes 0 mismatches; vitest in an overlay (live framework clone + H448a + H469) 14/14 passed; tsc (overlay, the 6 touched TS files incl. gates, adapters, projection): 0 diagnostics in them.

# H469 (wave 1201): stale plugin catalog check + one atomic regenerate command

## Findings
- The generated plugin/component catalog is the output of the generator contracts `plugin-registry` (output `✏️s/🧑‍💻dev/🧩️catalog/🤖️generated`, 74 rows in `🔌️plugins.json`, generate target `@semio-tech/s-dev-composition:generate`) and `framework-plugin-registry` (`…/🔌️plugin/📇️registry/🤖️generated`), both rendered by `renderCatalogFiles` in `🔌️plugin/📇️registry/📽️projection`. The output is gitignored (`**/🤖️generated/`), so it is per-machine: a split that lands without a regenerate leaves every peer's catalog stale (live example: no `stdio-text` row).
- Old publish (`publishCatalogFilesV1`) deleted unexpected files first and wrote file by file: a failure mid-way left a half catalog.
- Decision: the land overlay holds no plugin tree and the catalog is untracked, so a changeset cannot carry its regenerated catalog. The land gate therefore refuses a changeset that touches catalog sources while the LIVE catalog is already stale (stacking changes on a stale catalog is the blocker); the changeset's own regenerate is enforced at edit time on the live tree, where the lane turns broken until `regenerate` ran.

## Staged
- New `📚️library/🏗️build/🕸️graph/🧾️registry-consistency/🔁️generated-catalog/` (`🟦️.ts`, `📜️script.ts`, tests + corpus + Python oracle): `catalogStalenessV1` (preview vs disk: missing/changed/extra files, missing/extra plugin rows), `catalogScopeOfChangeV1` (manifests, project files, artifact definitions, composition json inside plugin trees), bilingual finding lines ending in the command, `checkCatalogsOfChangeV1`, `regenerateCatalogsV1` (exclusive lock `.cache/plugin-catalog-regenerate.lock`, regenerate each contract, second preview must be fresh, cancel before the next generator), real ports (contracts from taxonomy generatorContracts, preview through the owner's preview script, regenerate through `repo run <target>`).
- Edit health (H448a registry lane, no schema/route change: Cargo.toml already routes to it): `editOutcomeOfCatalogV1` + `mergeEditOutcomesV1`; `registryRunnerV1` merges owner-row findings with catalog staleness; broken outcome names the changed manifests, rows, files and `repo run repo-policy:regenerate-plugin-catalog`.
- Land: the H448a `owners` gate also checks catalogs (skip only when neither applies); `ports.catalogs` injectable.
- Single command `repo run repo-policy:regenerate-plugin-catalog` (+ read-only `check-plugin-catalog`) in `⚖️laws/📋️project.json`; exit 1 if still stale; progress to stderr.
- Atomic publish: `publishCatalogFilesV1` writes a sibling staging dir, swaps it in by two renames (previous restored on failure), so a failed render/write keeps the old catalog whole. Gap between the two renames is microseconds (Node has no rename-swap).

## Not proven / risks
- Never ran: `repo land check`, the real preview ports on a real tree (preview of `plugin-registry` needs the s-dev-composition script), the land `owners` gate with catalogs, the project.json targets, taxonomy admission of the new `🔁️generated-catalog` folder and its `📜️script.ts` (a taxonomy kind may need registering).
- Edit-time cost: one preview per contract per touched manifest burst (10 s lane gap, load ceiling of the lane).
- No land/edit-health unit tests added to H448a's files (kept staged files minimal); adapter outcome is tested from the new test file.

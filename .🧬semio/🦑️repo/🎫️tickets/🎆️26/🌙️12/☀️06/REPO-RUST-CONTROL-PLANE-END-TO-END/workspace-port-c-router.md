# Schema port C, stream "router"

## Native now
`compile`, `oracle`, `test`, `runtime-graph` are registered in `NATIVE` (now `["twins","parsers","compile","oracle","test","runtime-graph"]`). Catalog names (`generate|check|docs|audit|verify|entries`) are NOT yet in `NATIVE`, so the SelfRunner delegation and `schema-run` target stay.

- compile: `repo cargo -- test --locked -p semio-framework-schema --test schema-module-compile` with `SEMIO_SCHEMA_MODULE_COMPILE_OUT`, then atomic report publish (new crate `semio-framework-repo-build-reporting`).
- oracle: vitest under the ported policy (budgets, worker plan, coverage arguments, env), cancellable.
- test: bun harness, then always the oracle, exit is the union; torn catalog re-read once.
- runtime-graph: owned-route discovery via `discover_packages`, then `repo run project:target`.
- Child processes via `drive_tool` (process-group kill, timeout, cancellation -> 130, progress on stderr).

## Evidence
- Vectors recorded from TS with the repo bun (mode, budget, vitest, workers, report-name encoding) plus draft-07 schemas; Ajv validates both vector files (`workspace-port-c-router-ajv.ts`).
- Real checkout: native owned routes (181) are identical to TS `ownedScriptRoutes` (181, zero differences either way).
- cargo: command-schema 26 passed (incl. the real-checkout test); reporting crate 8 passed.
- Not done: end-to-end native `repo schema compile` run (cold cargo build too long); `repo test-file` for the TS tests fails on a missing `🧷️origin` module (TS tree issue, not mine).

## Gaps
- Publisher takes no `repository-build-reports` lease, no store-image custody/nlink/digest recheck; requires `.cache/b/o/m` to exist.
- Vitest: no learned worker ratio, no live host-capacity grant, no test-sandbox TMPDIR, no test protocol/guard args, no `PLAYWRIGHT_BROWSERS_PATH`/fleet mirror env; level budgets hardcoded; host memory unknown on Windows.
- Harness `bun <testDomain>/📜️script.ts test schema` remains a TS service of the test domain.
- No package declares a runtime-graph route today (exit 1 with message, same as TS).
- ordered-json: JS integer-like key ordering and lone surrogates not covered.
- Compile budget: native reads `SEMIO_BUILD_BUDGET_MS`; build mode from env only.

## Cut-over (pending catalog stream)
When catalog names are native: remove `OWNER_TARGET`, `Runner`, `SelfRunner`, `plan`, `run` from the router; drop `schema-run` in `📚️library/🎛️commands/🧬️schema/📋️project.json`; update the router tests/fixture and the `schema()` verb in `⌨️cli/🧭️repo-cli/🚦️verbs/🗂️workspace-command-verbs/🦀️.rs`.
TS deletable then: router `🟦️.ts`, `🎚️mode/🟦️.ts`, router `🧪️tests/🟦️.ts`, `📜️script.ts`, `schema-*` targets calling it. Other streams (list only): twin-projection and parser-projection `🟦️.ts`, `🔏️atomic-write/🟦️.ts`, `🔍️discovery/🧾️schema-scope-catalog/🟦️.ts`, `📊️reporting/🟦️.ts` once the catalog uses `semio_framework_repo_build_reporting::publish` (not `DirectoryReports`).

## Changed files (B = /Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library)
- B/🏗️build/📊️reporting/🦀️.rs, 📦️packages/🦀️rust/Cargo.toml, 🧪️tests/🦀️.rs, 🧪️tests/🧫️fixtures/📝️encoding/🔣️.json and 🧬️schema/🔣️.json (new)
- /Users/ueli/Documents/semio/Cargo.toml (member)
- B/🎛️commands/🧬️schema/: 🦀️.rs, 📦️packages/🦀️rust/Cargo.toml, ⏱️child-process/🦀️.rs, 🎚️mode/🦀️.rs, 🏗️compile/🦀️.rs, 📕️oracle/🦀️.rs, 🛂️test-gate/🦀️.rs, 🕸️runtime-graph/🦀️.rs, 🧪️tests/🦀️.rs, 🧪️tests/🛠️gates/🦀️.rs, 🧪️tests/🧫️fixtures/🛠️gates/🔣️.json and 🧬️schema/🔣️.json
- Ticket scripts: workspace-port-c-router-oracle.ts, -ajv.ts, -routes.ts

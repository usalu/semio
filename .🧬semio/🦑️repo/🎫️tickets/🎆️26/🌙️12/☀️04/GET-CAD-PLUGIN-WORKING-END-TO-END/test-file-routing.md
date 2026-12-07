# `repo test-file` routing for in-source suites and registrars

## Root cause
The refusal "imports none and is owned by config/nobody" (`runner.undeclared`) came from the rule table `🏗️build/🔬️test-file/🔣️.json`: the only rule that gives a file to its owning Vitest config (`vitest-config`) demanded `imports: ["vitest"]`, i.e. a `{test,it,describe}` import statement. Files that a declared config provably selects (via `include`, or `includeSource` + `import.meta.vitest`) but that import no named test API were refused:
- in-source suites (`if (import.meta.vitest) {...}`), owned through the config's `includeSource`;
- extension registrars (`import * as vitestRuntime from "vitest"` plus `registerTests…`) loaded by `🧪️tests/🎚️config/🟦️.ts`;
- test files named `🟦️.ts` (naming was never the problem; the config owns them).
Separately, `routeTestFilesV1` threw on the first refused file, so one bad file hid the routes of the whole batch.

## Changes
- `🔬️test-file/🔣️.json`: rule `vitest-config` accepts `imports: ["vitest","none"]`. The owning config is the evidence; nothing guesses a runner (a Bun import owned by a config still stays Bun, a file nobody owns is still refused).
- `🔬️test-file/🟦️.ts`: `testFileInSourceV1` (code-only `import.meta.vitest`, strings/comments ignored); an unowned in-source file now refuses with the specific `runner.in-source-unowned` (names the `includeSource` fix) instead of the generic message; new `routeTestFilesEachV1` routes file by file, collects each refusal, dedups shared case/oracle routes.
- `🔬️test-file/⌨️command/🟦️.ts`: uses `routeTestFilesEachV1`; every refusal is printed, the routable files still plan/run; exit 2 when a file was refused and nothing else failed (dry run too); failure (1) and incomplete (3) keep priority.
- `🔬️test-file/📖️texts/🔣️.json`: `runner.in-source-unowned` (en, de).

## Tests (test-driven, language-agnostic table)
- `🔬️test-file/🧪️tests/file-shape-routes.json` (+ `.schema.json`): file shapes (text, owner, config environment) to expected runner/environment/rule or refusal key, plus a batch case (routable and refused files mixed).
- `🔬️test-file/🧪️tests/file-shape-routes.test.ts`: validates the table with Ajv (third party), checks every shape against the independent Python reading of the rules (`🧭️runner/🧪️tests/🐍️oracle/🐍️.py resolution`), and the batch through `routeTestFilesEachV1`.

## Verification
- `repo test-file -- file-shape-routes.test.ts`: 1 passed (3 tests, 31 expects; Ajv schema, Python oracle parity, batch routing). The two neighbouring suites (`🧭️runner/🧪️tests/🟦️.ts`, `🧪️tests/🟦️.ts`) passed in the same `repo test-file` run.
- `repo test-file --dry-run` over the 51 CAD candidate files (in-source suites, extension registrars, `🟦️.ts` tests, `*.test.ts`): the batch now plans. Before, the first refused file aborted all. Now the 4 extension registrars and the in-source suites (actions, stately, artifact, inferences, examples, runtime) route to `vitest` through their declared configs; bun/plain files route plain.
- Remaining per-file refusals (exit 2, each printed): 25 files under `🧪️tests/🧪️semio-tech-cad-js-core-interactions/**` and similar that import no runner and no config includes. They are `registerTests…` helper modules that are loaded by an owner (`🟦️.ts` in-source suite), not tests: run them through their owner, as `asset-fixes.md` says. Left refused on purpose (nothing guesses a runner).
- Not covered: a registrar helper is not mapped to its loading owner; an unowned in-source file needs a project `vitestConfigs` entry with `includeSource` (the refusal now says so).

## Rust modules in a Bun suite tree (2026-12-06)
Root cause: `routeTestFilesV1` asked the test tables (`suites`) which suite owns a file before it looked at the extension, so a `#[path]`-included Rust module under a suite tree (`🏗️build/🏠️machine-state/🦀️.rs`) became a Bun suite route and failed as "filters did not match any test files".
- `🔬️test-file/🟦️.ts`: `testFileNativeExtensionV1` (cargo-test and go-test extensions never take the table route); `testFileIncludingCratesV1` (`git grep` on the last two path segments, nearest manifest names the crate, live root when inside a lane); `testFileCargoOrIncludedV1`: when the Cargo selection finds no manifest or target and other crates include the file, refuse (exit 2) with the new bilingual key `runner.cargo-included` naming those crates; otherwise the original refusal stays.
- Texts: `runner.cargo-included` (en, de). Not routed to the including crate's cargo test: the module has no test target of its own and the filter cannot be proven from the router, so it is refused with the crate names.
- Tests: batch case `a-rust-module-in-a-bun-suite-tree-is-never-a-suite-route` in `🧪️tests/file-shape-routes.json` (refusal, never a suite route) and a unit test for the extension check and the includer lookup (expects the dashboard daemon among the includers when git is present). The texts-used check in `🧪️tests/🟦️.ts` now scans the prerequisites module (`prerequisite.*` keys were reported unused).
- Result: `file-shape-routes.test.ts` 4 pass, `🧭️runner/🧪️tests/🟦️.ts` 19 pass.

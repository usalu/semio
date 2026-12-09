# Port C, stream catalog: native `repo schema generate | check | docs | audit | verify | entries`

## State
All six subcommands are native in crate `semio-framework-repo-schema-catalog` and listed in `NATIVE` of the router (`NATIVE: [&str; 12]`). The previous (rebooted) agent had already written the whole crate (ordered JSON, taxonomy, schema walk, corpus detection, schema document, export scan, scope inventory, catalog render, registry entries, commands) and the TS oracle vectors; this session verified, fixed and completed it.

Helpers the TS needs, natively: taxonomy authority and path matching (`catalog-taxonomy`), schema reads/document (`schema-document`, `ordered-json`), registry (`registry-entries`, draft-07 production-dump validation through `semio_framework_schema_validator`), Rust tokenizer (`semio_framework_rust_syntax::tokens`, reused for list-delta macro names), JS regex (`semio_framework_repo_discovery::js_regex`).

## Fixes this session
- `json::number_text`: faithful JS `Number::toString` (exponent form from 1e21, 1e-7, shortest digits) instead of Rust `{}`.
- `json` parser: JSC messages for `\u` escapes (`\u must be followed by 4 hex digits`, `"\uXXXX" is not a valid unicode escape`), errors of a second surrogate escape propagate, keyword literals match as prefix (`nulll` -> `Unable to parse JSON string`).
- Tests: `Hidden` in a `// struct Hidden` comment is declared in TS too (regex scan does not strip comments), only macro names are token based; threshold of compared commands 38 (the 38 native runs of the 40 recorded); the stale ignored test "real checkout byte identical to tracked files" was removed (the tracked catalog is stale on the live checkout in TS too, finding `schema-catalog-stale`) and replaced by an ignored recording test (`SEMIO_CATALOG_REAL_OUT`).

## Proof
- Vectors (`/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔍️discovery/🧾️schema-scope-catalog/🧫️fixtures/🔣️.json`, schema `🧬️cases.schema.json`, JSON parser rows `📖️json-errors.json` + schema): recorded from the TS `SchemaScript` with bun (`workspace-port-c-catalog-oracle.ts`, `workspace-port-c-catalog-json-oracle.ts`): 10 mini repositories, 40 runs, inventory/catalog/document/diagnostics/modules and stdout, stderr, exit code and files written of every run. Third party: `workspace-port-c-catalog-ajv.ts` validates the fixtures with Ajv; the Rust test validates them with the draft-07 validator.
- `cargo test -p semio-framework-repo-schema-catalog`: 13 passed, 0 failed (1 ignored: the real checkout recorder). Includes German wording, cancellation (exit 130 before any write), production dump seam, regexp-vs-fast-scanner fuzz (4000 random sources x 5 formats x 5 names), shared diagnostic code table equals the TS import.
- Real checkout, TS vs native in non-mutating modes (script `workspace-port-c-catalog-real-ts.ts` for TS, ignored test `the_non_mutating_modes_on_the_real_checkout_...` for native): `generate --check` identical (stale, exit 1), `audit` stdout/exit identical and the written `📊️schema-audit.json` (full catalog, 8757 modules, findings) and `📓️schema-audit.md` byte-identical; `check --report`: 14313 findings / 5992 scopes, per-code counts identical, report file identical in 14310 of 14313 lines. The 3 differing lines are one module (`unit-cache/🍎️sdk-environment` moved to `launcher/🍎️sdk-environment` by another agent between the two runs), not a port difference.
- Native real-checkout cost: about 27 minutes under heavy machine load (TS about 6.5 minutes in the same harness): see gaps.

## Gaps
- On the live checkout the TS `check` stops after the counts with an environment import error from bun (`Cannot find module ...cargo/🚪️launcher/🧬️schema/🔣️.json` in the test domain package of the moment, a concurrent move), so the final `shared-code-table=…` line was not comparable there; the native line (`shared-code-table=46 unshared-codes=0`) equals the TS one in the vectors (sandbox repos with the real test domain).
- `verify`/`entries` run the registry producer through the `repo cargo` ingress (`CargoRelayProducer`); proven with injected dumps and a cancelled/failed producer, not end-to-end on the live checkout (cargo build of `semio-framework-schema` export binary not run).
- JSON parser approximations (documented in tests): lone surrogates, integer-like key reordering for huge objects, `1e400`.
- Performance of the native inventory on the 8.7k module checkout was not optimised beyond the existing scanners (cancellation and progress lines are in place).
- The `repo` binary build was killed twice by SIGTERM from the machine (other agents), so the end-to-end `repo schema check` through the router was not run; the router compiles (`cargo check -p semio-framework-repo-command-schema`).

## Changed files
- /Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔍️discovery/🧾️schema-scope-catalog/📖️ordered-json/🦀️.rs
- /Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔍️discovery/🧾️schema-scope-catalog/🧪️tests/🦀️.rs
- /Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🧬️schema/🦀️.rs (NATIVE)
- Ticket: workspace-port-c-catalog-real-ts.ts, workspace-port-c-catalog.md (earlier, by the previous agent: the crate modules under /Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔍️discovery/🧾️schema-scope-catalog, fixtures, workspace-port-c-catalog-oracle.ts, -json-oracle.ts, -ajv.ts)

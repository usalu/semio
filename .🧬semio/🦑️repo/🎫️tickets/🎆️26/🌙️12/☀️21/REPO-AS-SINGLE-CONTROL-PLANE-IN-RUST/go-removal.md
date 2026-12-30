# 🗑️ Removing the uncalled Go programs

Status: **nothing deleted, waiting for one yes.** M = `🧰️framework/🛍️products/🦑️repo/🔨️modules`. Checked on the live tree on 2026-12-22.

## The decision

Nothing builds or launches the Go CLI (`M/💻️client/⌨️cli/📦️packages/🐹️go/📦️main`): no script, hook, MCP config or CI step. `@semio-tech/repo-client:dev` and `:build` run the Rust binary. So removing it changes no behaviour anyone runs today. It removes code that was never ported, and the second implementation that 49 cross-checks rely on.

**Size: 573 Go files, 157,832 lines** (not about 80,000: module tests outside `📦️packages` add about 59,000 lines).

One yes means: port nothing from section 1, build the missing cross-checks of section 2 (or waive them), then delete in the order of section 3. Say which of the gaps G1–G4 must be ported first.

## 1. Modules, replacements and gaps

Kept, because live Go programs (launcher, coordinator, MSVC bootstrap) need them: `events`, `identity`, `languages`, `launcher`, `model`, `search`, `workspace`, `yaml`. `repo/go` (`M/📚️library`) is not part of this removal.

### Gaps found

| | Go can, Rust cannot |
|---|---|
| **G1** | **Policy analysis.** Go has the policy groups `code, dev-docs, sketchpad, repo, system, folder, file, compose, dependency-boundary` and can run a chosen subset. Rust `analyze` runs header, section (with definitions) and requirements only. 38 statute ids appear only in Go: all `file/name/*`, `folder/name/*`, `file/illegal/*`, `folder/illegal/*`, `code/comment*`, `code/emoji`, `code/docs`, `code/doc/missing-readme`, `code/unicode/*` and several `code/section/*`, `code/file/missing-*`; also `dependency-boundary`. TypeScript laws may cover some of them; not checked rule by rule. |
| **G2** | `analyze <id>` prints kind, label, summary and URI of one entity. Rust `analyze [scope]` is a breach analysis. |
| **G3** | **MCP resources.** Go serves `repo://statutes`, `repo://checkpoints` and per-entity templates for bundle, folder, file, section(s), definition(s), goal, policy, statute, contributor, checkpoint. Rust serves nine collections and `repo://ticket/{id}`. |
| **G4** | **Coordinator server:** Go posts tickets to `/api/v1/ticket` (client) and `/api/v1/tickets` (tickets). Rust only reads `/api/v1/auth` and emits `/api/v1/events`. |

Also check: the MCP tools `section_move`, `file_integrate`, `section_extract` are handled in Rust (`M/⌨️cli/🔌️mcp-verb`), but the 12-name list in `M/🔌️mcp/🗄️repository` lacks them. I did not start a server to see which list is published.

### Compared and equal

- **Commands and flags:** every command and flag of the Go client has a Rust counterpart (except the meaning of `analyze`, G2). Rust has more.
- **GraphQL:** the same 29 queries and 32 mutations.
- **Hook events:** all 27 Go event slugs exist in Rust.
- **MCP prompts:** the same four.

This is a comparison of declarations. I did **not** compare output or edge cases verb by verb, and I did not run the cross-language cases.

### Per module

| Go module | What it does | Rust replacement (under M) | Gap |
|---|---|---|---|
| `client` `💻️client/⌨️cli` | old CLI, hooks, MCP server, policies | `⌨️cli/📦️packages/🦀️rust`, `⌨️cli/🔌️mcp-verb`, `⌨️cli/🧭️repo-cli/🚦️verbs` | G1–G4 |
| `cli` `⌨️cli/📦️packages/🐹️go` | Go twin of the Rust CLI; imported only by its tests | `⌨️cli/📦️packages/🦀️rust` | policy selection (G1) |
| `graphql` | schema and resolvers | `🔗️graphql/📦️packages/🦀️rust`, `🏗️repo-schema`, `🗄️fs-context` | none in the operation list |
| `statutes` | policies, breaches, autofix | `📜️statutes/📦️packages/🦀️rust` | **G1**; autofix not compared |
| `tickets` | ticket lifecycle | `🎫️tickets/📦️packages/🦀️rust`, `🧱️core` | G4 |
| `hooks` | agent and git hook handling | `🪝️hooks/📦️packages/🦀️rust` | none in events |
| `todos` | todo scan and drafts | `📝️todos/📦️packages/🦀️rust` | none found |
| `goals` | goals | `🎯️goals/📦️packages/🦀️rust` | none found |
| `contributors` | contributors, sessions, checkpoints | `🧑️contributors/📦️packages/🦀️rust` | none found |
| `codebase` | technologies, bundles, files | `🗂️codebase/📦️packages/🦀️rust` | none found |
| `move` | move, extract, integrate, rename | `🚚️move/📦️packages/🦀️rust` | none found |
| `providers` | git, GitHub, agent clients | `🧩️providers/📦️packages/🦀️rust` | none found |
| `metrics` | lines of code | `📊️metrics/📦️packages/🦀️rust` | none found |
| `tree` | monorepo tree, mermaid | `🌳️tree/📦️packages/🦀️rust` | none found |
| `testrunner` | test planning and result parsing | `🏃️test-runner/📦️packages/🦀️rust` | none found |

"None found" means none at command and operation level.

## 2. Cross-checks that depend on Go

No non-Go test reads these Go sources as data. The dependency is the shared cases (`🧪️tests/<case>/🥒️.feature`) with one adapter per implementation: 68 have a Go adapter.

- **19 keep a second implementation** (a `🟦️.ts` adapter): contributor identity; goal codec; GraphQL SDL dump, variable coercion, syntax errors, parsing, execution; hooks blocking, session logging, plan steps; numstat, LOC aggregation; GitHub transcripts, git; breach cache; test result parsing; ticket codec, issue sync; todo markdown.
- **49 would be left with Rust alone.** Their features are tagged `@no-oracle-*` or name no third-party check.

| Module | Missing after removal | Possible reference |
|---|---|---|
| ⌨️cli (8) | render formats, MCP handshake, export records, usage text, test planning, command parsing, GraphQL round trip, hook dispatch | official MCP SDK and Ajv for protocol and records; recorded golden vectors for text |
| 🗂️codebase (4) | bundle detection, artifact ids, workspace walk, ignore | `git check-ignore`, `git ls-files`; Python oracle |
| 🧑️contributors (2) | session kind, checkpoint listing | Python oracle |
| 🎯️goals (3) | id scheme, lifecycle, tree rendering | Python oracle |
| 🔗️graphql (3) | unsupported syntax, mutations, execution errors | `graphql` npm package (already used by 5 cases) |
| 🪝️hooks (2) | event normalisation, result formatting | Ajv on the schema plus Python oracle |
| 📊️metrics (2) | time bucketing, benchmark summary | Python `datetime`, `statistics` |
| 🚚️move (5) | section move, file and folder move, extract, integrate, rename casings | Python oracle |
| 🧩️providers (2) | hook output format, MCP client kind | Ajv on the schema |
| 📜️statutes (4) | analyze, autofix, ignore directives, catalog | Python oracle (largest item) |
| 🏃️test-runner (4) | planning, scope ids, runner detection, cancellation | Python oracle |
| 🎫️tickets (2) | lifecycle, id scheme | Python oracle |
| 📝️todos (3) | scanning, todo to ticket, drafts | `📝️todos/🔮️oracles/🐍️.py` exists; extend it |
| 🌳️tree (5) | tree build, mermaid, filtering, sorting, goal/statute/territory trees | Python oracle |

Before step 3: remove one Go adapter and run the harness, to confirm it accepts a case with one adapter. Not checked.

## 3. References and order

181 files outside the deleted code mention the removed modules (426 mentions). Most are Go adapters, which go with them, and `bun.lock`/`package.json` entries of the TypeScript package, which stays.

Each step leaves the tests green.

0. **Backup:** have the archivist commit the tree (section 4).
1. **Cross-checks** of section 2, written while Go can still confirm the vectors.
2. **Port** the chosen gaps.
3. **Untie tests that use the doomed code:**
   - `📚️library/🧪️tests/🚦️test-dispatch/🟦️.ts` compiles the client test binary as a probe: give it another Go package.
   - `📚️library/🧪️testing/🐹️go-plan/💾️overlay/🧪️tests` (test, fixtures, schema) name the `cli`, `tickets`, `graphql` projects.
   - `📐️model/🧪️tests/🔣️json-encoding-conformance/🐹️.go` imports `repo/tree` (the only kept Go file that imports a removed module): drop that part.
   - `📚️library/⚖️laws/🚷️raw-process-spawn` (test and allowlist), `🧰️direct-tool-spawn/🧾️ledger`.
4. **Client project:** keep `@semio-tech/repo-client` with `dev` and `build`; drop `test`, `test-entity-kinds`, `generate-entity-kinds`, `check-entity-kinds`, `preview-generated`, the Go projection under `🏷️entity-kinds`, and `.gitignore:124`. Update `taxonomy.json` (generator entry), `⌨️cli/🧪️tests/🏁️workspace-entrypoint`, `🏗️build/🕸️graph/🦀️rust/📥️intent/🧪️tests/📤️arguments.ts` and `🏗️build/🧭️invocation` (`workspace:test repo-client`).
5. **Delete**, consumers first (no cycles). For each wave delete the packages, their Go tests and adapters, `project.json` and `📜️script.ts` of the Go package, and the `go.work` lines in one batch:
   1. `client` (with main), `cli`
   2. `graphql`, `hooks`, `metrics`, `tree`
   3. `testrunner`
   4. `todos`
   5. `tickets`
   6. `contributors`, `goals`, `move`
   7. `codebase`, `providers`
   8. `statutes`
6. **Registries and text**, in the same batch as the wave that needs them:
   - `.github/dependabot.yml` (16), `📋️build-owners.json` (46), `taxonomy.json`
   - `📚️library/⚡️caching/💾️storage/🧾️ledger/🔣️policy.json`
   - `📚️library/🏗️build`: `⚙️operations` catalog, runtime and help, `📏️incremental` workloads and SLO, `🕸️graph` schema, `🎯️targets`, `🏃️execution/🔒️hermetic`, fixtures
   - `📚️library` other fixtures: package source classification, taxonomy snapshot, licence authority, executable owners; `🖼️assets/🏠️owner-projection-policy`
   - `🔌️mcp` build surface asset and fixture; `🧰️framework/🔨️modules/🏃️process/🧰️tools/🔣️.json` and the compiler syntax fixture
   - oracle registry of `🎫️tickets`, features of `🔓️open-close-reopen-lifecycle` and `🧬️scope-identifier-normalisation`, schemas of `🌳️tree` and `📊️metrics`
   - READMEs and `@see` lines in Rust (`⌨️cli`, `🌳️tree`, `📊️metrics`, `📜️statutes`, `🗂️codebase`, `🚚️move`); `⌨️cli/README.md` still names a removed Go backend under `💻️client/🔌️mcp`
   - Regenerate generated files with their generators; do not edit them by hand.

Run after every wave: `bun test` of `go-plan` (including `🕳️unregistered`) and `go-layout`, the law tests, `go vet` of the kept modules, and the harness for the touched cases.

## 4. Uncommitted content

No Go file and no package file in scope is untracked. These differ from HEAD and would lose those changes without a commit:

- `M/💻️client/⌨️cli/💡️graphql-enums/🐹️.go` (staged and unstaged)
- `M/💻️client/⌨️cli/🧪️tests/💪️effort/🐹️.go` (staged and unstaged)
- `M/💻️client/⌨️cli/📰️todos/🐹️.go`
- `M/📝️todos/📦️packages/🐹️go/{🌲️tree,🏛️core,🔍️parsing,🔓️lifecycle}/🐹️.go`
- `M/🔗️graphql/📦️packages/🐹️go/📰️todos/🐹️.go`

`node_modules` in the client's TypeScript package is ignored and reproducible. The Go entity-kind file is generated and absent.

## 5. Totals and what gets faster

| Module | Go files | lines | of which tests (lines) |
|---|---:|---:|---:|
| client | 214 | 69,055 | 24,702 |
| cli | 70 | 19,378 | 8,389 |
| graphql | 58 | 11,775 | 3,959 |
| tree | 26 | 9,554 | 4,564 |
| tickets | 27 | 8,874 | 2,366 |
| hooks | 27 | 8,611 | 4,906 |
| statutes | 28 | 5,947 | 2,293 |
| testrunner | 18 | 5,455 | 1,325 |
| providers | 16 | 3,659 | 1,513 |
| todos | 19 | 3,142 | 1,414 |
| codebase | 15 | 2,819 | 915 |
| move | 12 | 2,797 | 1,658 |
| contributors | 13 | 2,291 | 529 |
| metrics | 14 | 2,245 | 421 |
| goals | 16 | 2,230 | 501 |
| **total** | **573** | **157,832** | **59,455** |

The client main module (15 lines) is counted in `client`.

- **Go work:** 16 of 32 `go.work` modules and 14 Go test projects disappear; 56 % of all Go lines (157,832 of 280,901).
- **Overlay planning** (measured once): 2.4 s for the removed modules, 1.3 s for the kept ones.
- **Hashes and scans:** no noticeable gain. The files are 573 of 382,934 tracked files and 5 MB of 9.6 GB.
- The Go toolchain is still needed for the kept modules.

The main gain is one implementation less to change for every feature, not speed.

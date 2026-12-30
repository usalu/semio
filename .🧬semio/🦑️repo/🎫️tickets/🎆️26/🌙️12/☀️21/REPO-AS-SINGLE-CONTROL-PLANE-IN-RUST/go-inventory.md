# 🐹 What still needs the Go code of `repo`

Read-only audit of 22.12.2026: 573 files, 157,832 lines. M = `🧰️framework/🛍️products/🦑️repo/🔨️modules`. Nothing was built or deleted.
Proven = found by search; inferred = marked so. Before any deletion the searches are repeated.

## Delete first (no caller found)
| What | Lines prod / test | Evidence |
|---|---|---|
| M/🖥️server/🎛️coordinator Go, both modules, and the committed 9.5 MB arm64 binary `server` | 7.3k / 2.5k | Dockerfile builds the Next.js server; live coordinators are TypeScript and Rust; its 4 shared cases also have Rust adapters |
| M/🔩️native/🥾️bootstrap/🪟️msvc Go | 1.6k / 0.9k | no caller in TS, Rust, PowerShell, shell; inferred, check on Windows first |
| Go `📦️main` of client and launcher | | nothing builds them; `dev`/`build` run the Rust binary |
| Rust verb `benchmark` (M/⌨️cli/🧭️repo-cli/🚦️verbs/📊️code-metric-verbs/🦀️.rs:195-216) | | runs `compose_benchmark.go`, which does not exist, so the step always skips |

Searches: `.github` names the paths only in `dependabot.yml` lines 37, 59, 60, 61, 65; `go.work` lines 5, 13, 22, 23, 24; no matches in `.devcontainer`, `nx.json`, `package.json`, `.bazelrc`, `.bazelversion`, `MODULE.bazel`, `README.md`, `AGENTS.md`, `Cargo.toml`, Dockerfiles, compose files, `project.json`, Markdown outside the Go folders.

## Still needed
- Naming and illegal-file rules (corrected by a6e67790f0c130e19; checked by reading M/📜️statutes/📏️rules/{🦀️.rs,🔤️names/🦀️.rs}, 🧬️schema/🔣️statutes.json `messages`/`retired`/`pending` and M/🪪️identity/🛣️path/🟦️.ts): `file/name/*`, `folder/name/*` and `folder/illegal/empty` are **already checked in Rust** (`path-name` and `empty-directory` rules) and the name rule also exists in TypeScript (`pathEmojiStatuteFindings`). `file/illegal/use-godfile` and `code/comment/jsdoc` are retired in the catalog (the godfile list `.🧬semio/🦑️repo/📁️files.json` does not exist). Only `code/comment/inline` and `code/comment/block` were `pending`; the Rust port is in T/ports/naming-rules/ (apply.py, not applied, not compiled), narrowed to comments inside definitions. The `compose/no-ui-dependency` policy is retired in the catalog as `compose/import/no-ui-dependency` (no compose source left): drop it. (This corrects an earlier note that it was not in statutes.json.)
- Launcher version: M/🚀️launcher/🔖️current/🟦️.ts:19 reads `const Version` from M/🚀️launcher/📦️packages/🐹️go/🏛️core/🐹️.go. Move it to JSON.
- Dependency kind `go` (`go work sync`, M/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🏗️native/🟦️.ts:94-98): goes together with `go.work`.
- Client gaps, re-checked (ports/go-removal/README.md): G1 policy groups, G2 `analyze <id>`, G3 MCP resources are covered in Rust; only G4 (posting tickets to the coordinator) is open. Also open: the Rust coordinator has no cancellation or progress, and three of the coordinator's four shared cases have no TypeScript adapter.

## Test oracle only
108 feature folders have a Go adapter: 95 also Rust, 33 also TypeScript. Only 13 cases have Go alone: 12 in M/🚀️launcher/🧪️tests, 1 in M/🏠️workspace/🧪️tests. The TypeScript host-parity test (M/🧪️test/🖥️host/🏗️materialization/🟦️.ts:184-213) runs M/🧪️test/📦️packages/🐹️go; `🔒️oracle-dependencies` runs `go list -deps`. CI runs Go tests through `repo affected --targets=build,test` (build-system.yml:559-566).

## Order (tests green after every step)
0. Dead references: benchmark task, dependabot lines, stale comment in `.github/actions/repo-launcher/action.yml:4`.
1. Coordinator Go and binary (~9.8k). 2. MSVC Go (2.5k). 3. Version to JSON, launcher Go (10.8k), its 12 Go-only cases ported first.
4. Naming rules to Rust (1.5-2.5k Rust lines, inferred). 5. M/⌨️cli/📦️packages/🐹️go (19.4k, imported by nothing).
6. Client (69k) after G1-G4 (3-5k Rust lines, inferred). 7. graphql, tree, tickets, hooks, statutes, test-runner, providers, todos, codebase, move, contributors, metrics, goals.
8. model, languages, workspace, search, events, identity, yaml, library (~29k), last. `framework/filesystem/durability` belongs to the framework product and is out of scope. For the framework product: its Go module (`🔨️modules/📁️filesystem/🛡️durability/📦️packages/🐹️go`) loses its only importer when the Go coordinator goes; left untouched here (checked: the coordinator's `go.mod` files are the only ones that require it).

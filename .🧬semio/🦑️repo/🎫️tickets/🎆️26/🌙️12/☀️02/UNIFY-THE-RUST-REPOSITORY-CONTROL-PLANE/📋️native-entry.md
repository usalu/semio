# Rust Repository Entry Point

The installed Rust `repo` dispatches repository verbs, the dashboard and MCP in process. Dashboard child invocations retain the dashboard route when they re-execute the shared native executable. The build operation index comes from the repository catalogue. Rust renders localized help and version diagnostics before it starts a backend. Build commands and workspace scripts use the adjacent `repo-build` executable, which retains the pinned Bun runtime, build coordination and cancellation. The stage-zero launcher supplies the build entry for an unpackaged Rust CLI. On Unix, backend dispatch replaces the current process. On Windows, the child inherits the terminal handles and the frontend returns its exit code.

The `repo-mcp:build` recovery target stages Go separately from the native frontend and publishes both files together from verified Rust compiler output. Installation records both digests. The native CI entry prepares the pinned Rust toolchain. The Go and TypeScript-owned alternate build targets write only the standalone Go artifact. The Go MCP implementation routes child operations through the public sibling when invoked as `repo-build`.

## Installation Check

The canonical `repo run repo-mcp:build --skip-cache` waited for host memory for 516 seconds before cancellation. The fallback built both programs with the pinned compilers in the ticket-local target. A ticket-local Cargo lock copy kept the fallback independent of concurrent workspace lock updates. The verified pair was published through the existing atomic artifact publisher and installed by the normal user installer.

The macOS ARM64 host selects `/Users/ueli/.local/bin/repo`. SHA-256 matched the exact staged pair, cached output and installed receipt for both `repo` and `repo-build`. A symlinked invocation reached the adjacent backend with the stage-zero lookup disabled. Windows and Linux paths, paired publication and the locked Windows backend rollback were exercised through fixtures. Live installation verification was on macOS ARM64.

## MCP Check

The staged and installed Rust executable returned the same fully paginated contract as the fresh Go process in all six client profiles. Equality included initialization, all 70 tool definitions, input schemas, output schemas and annotations, 9 resource definitions, 4 prompts, empty resource templates, task declarations and the empty task listing. The prior Go installation listed 69 tools. The fresh pair includes `ticket_page`.

The fresh Go process returned the authored scoped file and folder JSON for two independent directories and the empty case. The live Rust SDK task check exercised `tools_list`, progress, assigned-session attribution and result retrieval. The separate native transport suite passed 26 tests, including task cancellation and session-scoped task lookup.

## Startup Check

English and German help, version output, native ticket help, MCP help and explicit-profile MCP dry-run passed. Seven-run installed prototype medians on the same host were:

| Command | Installed Rust | Prior Go |
| --- | ---: | ---: |
| `repo --help` | 7.22 ms | 41.66 ms |
| `repo ticket --help` | 6.82 ms | 8.99 ms |
| `repo run --help` | 6.33 ms | 39.36 ms |
| `repo --version` | 4.49 ms | 9.32 ms |

## Source Checks

The focused SQLite, Ajv, installer and CI checks passed 17 tests with 2,165 assertions. The shell-profile case requires an issued repo test parent and was filtered from the light test run. The two Rust entrypoint tests, Rust dashboard child-prefix test and targeted Go frontend and description fixtures passed. The pinned Rust version and ticket process vectors also passed.

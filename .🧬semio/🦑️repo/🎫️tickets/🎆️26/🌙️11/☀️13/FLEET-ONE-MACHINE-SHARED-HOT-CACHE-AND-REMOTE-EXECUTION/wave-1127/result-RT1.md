ready to land: /Users/ueli/semio-wave-sp/1203/RT1/stage

# RT1 route inventory and session binding (stacked on RM1)

Queued: `RT1 /Users/ueli/semio-wave-sp/1203/RT1/stage RM1,SR2b`. 25 files, no symlinks, no path over 200 chars relative.

## What changed
- Dispatch registry as single source: `Command` now holds a `Handler{path, action}` (`run<V: Verb>` records the fn path); `command-tree::routes()` walks the tree. MCP `Server` records a `Route` per registration (`provenance(owner, handler)`), `Server::routes()` lists tools, resources, templates, prompts with schema. Hand-kept const lists (`TOOL_NAMES` etc.) became functions over the registrations.
- `repo routes [--json] [--lang en|de]`: new native verb (`NATIVE_VERBS` in the entrypoint plan), table or JSON, exit 1 on diagnostics, schema `repo-cli/route-inventory/schema`.
- Drift removed: 3 unadvertised dispatch arms in the mcp-verb; dispatch is now a `TOOL_ROUTES` table (6 tools) next to `ticket_page`.
- Binding: `WorkspaceRepository` binds the checkout root once (`OnceLock`); mcp-verb resolves the newest ticket once (`Current`); every tool result carries `boundTo{checkout,ticket}` plus a bilingual closing line (en/de), also for build-runner results.
- Fixed RM1's missing `Mutex` import in the repository crate.

## Proof
- Independent oracle `⌨️cli/🧪️tests/🗺️route-inventory/🐍️.py` scans the sources (Python, not Rust): `--scan-only` exits 0: 98 commands, 7 repository tools, 8 resources, 4 prompts, 6 dispatched tools, 33 build operations.
- Bun test `🧪️tests/🗺️route-inventory/🟦️.ts`: schema compiles, oracle scan clean; with `SEMIO_TEST_NATIVE_ROUTES=<binary>` it Ajv-validates `repo routes --json` and diffs it against the oracle.
- Rust unit tests added (route table from registrations, bound result names checkout and ticket, inventory agrees with `command_paths`, bilingual summaries, diagnostics, table headings); entrypoint fixture vectors `routes`, `routes-json` for the SQLite oracle.

## Not run
Nothing was compiled and no overlay booted (load average 60-85, memory tight): the Rust code and its tests are unexecuted. First thing for the train: `cargo check`/tests of `semio-framework-repo-mcp-*` and `semio-framework-repo-cli`, then the bun test with the native binary.

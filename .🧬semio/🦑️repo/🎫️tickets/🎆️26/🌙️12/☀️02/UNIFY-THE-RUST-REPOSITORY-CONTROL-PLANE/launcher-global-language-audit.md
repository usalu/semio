# Installed Launcher Global Language Audit

Installed subject: `/Users/ueli/.local/bin/repo`. The ticket recovery seed is a build-script route and is not equivalent to this launcher. `--lang=en --help`, `--lang=en --version`, `--version --lang=en`, and `--lang=en capacity status --help` succeeded. `--lang=en dashboard --help` and `--lang en dashboard --help` returned unknown dashboard, although `dashboard --help --lang=en` and `--repo=<checkout> dashboard --help` succeeded. No dashboard was launched.

`--lang=en mcp --help` looks successful, but an actual initialize request showed a different server capability: `mcp` advertised `capabilities.tasks`, while `--lang=en mcp` did not. `mcp --lang=en` returned the native MCP argument error. Both leading `--lang=en --repo=<checkout> mcp` and `--repo=<checkout> --lang=en mcp` used the non-task-capable route in this installed subject. A successful help response alone therefore does not prove native MCP routing.

`⌨️cli/🚪️entrypoint/🦀️.rs` consumes the leading repository prefix before fast help/version and planning. `⌨️cli/🧭️repo-cli/🚪️entrypoint/🦀️.rs:153–181` selects MCP only after the repo prefix and dashboard only at argv position zero; `build_operation_index` recognizes global language for build owners. The native MCP option parser must also accept the forwarded language. Mixed `--repo`/`--lang` ordering must bind the same physical workspace, preserve complete prefix and opaque `--` tail, and reject malformed or duplicate values as declared.

The shared route vectors live in `⌨️cli/🧫️fixtures/🚪️entrypoint/🔣️.json`; their independent SQLite oracle is `⌨️cli/🧪️tests/🚪️entrypoint/🟦️.ts`, and the Go planner tests consume the legacy `kind` and `arguments` fields. The SQLite oracle was updated to check native language/repository prefixes independently while retaining legacy Go expectations; its existing vectors passed 325 assertions. Extend neutral vectors for both option spellings, interleaved repo selection, malformed values, opaque tails and private-worker boundaries, and verify native MCP initialization capabilities with an explicit root.

## Native port correction

Three leading root/language combinations previously initialized a reduced MCP server without task support. A trailing language flag exited 1. The domain invocation with the global JSON flag also lacked tasks. The frozen debug executable reproduced all five outcomes against its ordinary native MCP control. The Rust planner now selects the native port across language and workspace prefixes. The launcher binds the selected physical root and validates the language through the shared locale policy. The domain MCP handler now constructs the workspace server with the same registered tools. The public process test exercises six spellings. The independent SQLite and schema suite passed 337 assertions. Corrected process evidence awaits a fresh executable.

[Historical process matrix](🗑️generated/routes/mcp-port-debug-before.jsonl) · [Independent public process check](verify-mcp-port-process.py)

After four native prefix vectors and the matching MCP schema value landed, the independent SQLite/Ajv oracle passed 337 assertions. The retained Go implementation is `🚀️launcher/📦️packages/🐹️go/🏗️entry/🐹️.go`; its `🧪️tests/🧭️route-contract/🐹️.go` reads the legacy `kind` and `arguments` fields. The registered `@semio-tech/repo-launcher-go:test` target was submitted through the managed runner; it is queued for capacity, so no passing Go result is claimed.

Both managed test requests returned MCP timeout after 300 seconds without a result while waiting for capacity. The Go contract remains unverified by its runner.

A focused fallback subsequently passed the retained Go `TestRouteVectors` over the shared full vector set (including the four new cases): `ok github.com/usalu/semio/repo/launcher 0.212s`. After confirming no surviving matching owner, `canonicalGoPlan` provided its standard 35-source overlay in the ticket generated folder, and `repo tools exec --light --cwd=<launcher Go package> go -- test -buildvcs=false -overlay=<ticket overlay> -run ^TestRouteVectors$ -count=1 .` ran after the capacity owner admitted its 2048 MB request. No source was copied into the ticket.

## Corrected integrated public executable

The frozen 0371b799d24e executable passed six native stdio capability cases and three invalid option cases. It rejected unsupported and missing languages with the shared bilingual language message and rejected a flag used as a repository directory. Its two dry-run profiles returned without waiting for an open client pipe. All five maintained public process tests passed, with 62 assertions. The official SDK independently discovered the same 82 tools and ran actual Stage locks with the bare route, each mixed option order, and the domain JSON route. The retained Go route suite passed in 0.212 seconds and the independent SQLite test passed 337 assertions.

[Native process evidence](🗑️generated/routes/mcp-port-debug-after.jsonl) · [Maintained process suite](🗑️generated/routes/mcp-public-process-global-debug.log) · [Official SDK](🗑️generated/routes/mcp-stage-global-options-green.log)

Seven rotated samples per form measured process creation through receipt of a usable MCP initialize reply with stdin held open. The 0371 debug medians on the active Mac were 12.3 ms for bare MCP, 13.2 ms with leading language, and 13.3 ms with the JSON flag. Each reply advertised task support. These are warm debug measurements; production startup still needs the optimized subject. [Raw samples](🗑️generated/routes/mcp-debug-usable-latency.json)

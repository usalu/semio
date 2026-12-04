# Native Rust MCP Build Surface

## Catalogue and discovery

Rust derives the 63 build tools from the neutral operations catalogue, backend registry, and shared exposure policy. Discovery publishes the bilingual descriptions, accepted arguments, defaults, required alternatives, output schema, annotations, and task support. The server registers the derived tools alongside the existing repository tools and exposes the same coverage at `repo://build-surface`, including excluded operations and their bilingual reasons. The registry rejects an unknown operation, subcommand, flag, or tool kind, duplicate tools or inputs, and catalogue rows without an exposure decision.

## Task lifecycle

A task-augmented `tools/call` returns the task immediately. The original handler reports progress and supplies the result. Clients use `tasks/get` or `tasks/list` to see status, `tasks/result` to collect the original result, and `tasks/cancel` to stop the operation. Completion and cancellation emit status notifications. The task store caps retention at 24 hours and retains active workers across eviction. Disconnect cancels the tasks owned by the closing session. A result waiter cannot delay cancellation arriving on the same stdio connection. Calls without a task request keep their synchronous route.

## Verification

- The isolated Rust MCP suite passed all 26 tests, including paginated discovery, registry dispatch, neutral invocation fixtures, task admission, cancellation, progress, result metadata, and the single-worker framed stdio cancellation proof.
- The independent TypeScript catalogue suite passed all six checks against the shared policy and argument vectors. The task schema suite passed 19 assertions using Ajv and the JavaScript UTC date implementation.
- An installed-binary Codex MCP exchange completed a task-augmented `conformance_plan` call through stdio and returned the native plan, successful exit code, and related task ID.
- The Cargo workspace lock was changing during concurrent work. The isolated test manifest used the repository's Rust module sources and the existing dependency versions.

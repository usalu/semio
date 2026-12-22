# Live MCP component model route

The developer gateway now supplies the existing live model callback to `servePublishedMcpStdioV1`. It uses the observed, catalog-validated publisher and the original checkout and catalog checks in `stageLiveMcpModelV1`, runs prerequisites, and binds both stages to a contained issued invocation and the active request signal. The generated-input scan uses `all`: publisher plugin IDs are not necessarily playground variant IDs. The stages each retain their existing independent capacity admission, with no overlapping heavy parent grant.

The focused `mcp-live-model.test.ts` was red before the route was connected (1 failure, 2 passes; run 20261221T013600793Z-77904-kiv56s) and passes after (3 passes, 11 assertions; run 20261221T013656155Z-80797-x9an5m). Its neutral JSON model request is checked against an independent SQLite JSON result and covers cancellation and publisher mismatch. Source contract checks include all-input scanning and issued invocation/signal wiring. No model build was launched.

This avoids the MCP graph-child route for live checkout model requests. It does not promise that generated-input build requests or transitive build internals never need a graph: model preparation invokes the normal owned build child when generated requests exist. Held checkout requests retain their existing held route.

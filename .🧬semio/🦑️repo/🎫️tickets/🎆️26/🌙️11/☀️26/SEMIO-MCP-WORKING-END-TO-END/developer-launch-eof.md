# Developer Launch EOF

The actual `repo dev mcp stdio os` command with closed stdin previously printed an uncaught `MCP client input ended` error despite returning zero. The root command now catches only the exact EOF abort reason; other aborts and failures propagate. The same command now exits zero with empty output. A regression test spawns the command and asserts quiet termination.

With stdin open, initialize returned the warming gateway. With `.mcp.json` semio arguments, initialize also returned warming; a tools/list request after 20 seconds did not return before the probe was interrupted. Native readiness remains unverified.

The targeted regression passed via pinned Bun: one test, three assertions. The repo test-file request was cancelled while waiting on memory after snapshot capture.

The `.mcp.json` semio route defaults to prototype mode when SEMIO_BUILD_MODE is absent. Its retained executable and publication marker are present, as are both catalog files used by the initial probe. In a configured-argument probe with SEMIO_OS_MCP_BIN set to that retained executable, the gateway answered initialize and an empty tools/list, then reported waiting for interactive-service capacity: 290 MB requested, 1,754 MB short at the sampled instant. Admission of the executable and models had not yet begun. The stock launch checks an admitted executable receipt and complete publication marker before serving retained content; the override probe does not establish that stock admission succeeds.

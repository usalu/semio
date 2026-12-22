# Root birth duplicate

The root startup SyntaxError came from two exported `rootDevMcpBuildRequestV1` declarations in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/🟦️.ts`. The schema `McpBuildRequest` is exactly `[dev,mcp,build,os]`, equivalent to the duplicate inline predicate. Removed that duplicate, kept schema validation, and attached the existing descendant declaration docstring to `rootDevMcpBuildRequestsV1`.

Focused `mcp-build-birth.test.ts` passed 2 tests, 35 assertions, run `20261221T041358905Z-27633-gwpy3j`. No heavyweight build or launch was run by this investigation.

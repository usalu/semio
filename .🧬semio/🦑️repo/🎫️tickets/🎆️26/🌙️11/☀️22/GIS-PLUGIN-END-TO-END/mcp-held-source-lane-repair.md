# MCP Held Source Lane Repair

The release `prepareCheckout` route holds a real invocation-bound `HeldMcpCheckoutV1` containing the verified source root and digest, but `buildCut` passed only the root to Cargo product admission. The current lane requires a scoped held-cut authority for a distinct source. The inherited issued snapshot path had the same omission. Both now borrow the existing `withOrdinaryDescriptorLaneV1` inside their verified checkout lifetime and pass its token as `artifactLaneOrdinary`. The live-root and separate live-origin paths are unchanged.

The neutral producer law was red without the token (`20261220T083100170Z-14662-o5fwrv`) and now passes for explicit and inherited held cuts with SQLite event-order oracle. A real process-owner test creates a managed checkout and issued invocation/control, reproduces the missing-token refusal, verifies the exact held lane at the product boundary, and rejects wrong digest, sibling control and expired lane. Together with the source lane suite these passed 3/3 (`20261220T083205420Z-19181-lap8ae`); the existing snapshot branch and SQLite law passed (`20261220T083135692Z-17279-1lwvz4`). No live MCP process was changed and no end-to-end release run is claimed.

Reviewed hashes:

- `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📡️stdio/🏗️staging/🟦️.ts` `e21c6fe40adc0ab5a712d50a3f0c5e3c2a4d2cf5694afa49b8d53ce2f9c08692`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📡️stdio/🏗️staging/🧪️tests/held-lane.test.ts` `7310803e606ab921f966b49b73e528775c467a9977cb28ec6fa0c625c46084c3`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📡️stdio/🏗️staging/🧪️tests/held-lane.json` `39262a899265bb9ac16ad0b5dc12072348e6874e1c3b604347f358e300a99ec1`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📡️stdio/🏗️staging/🧪️tests/mcp-checkout.test.ts` `aa0d62f191fa3c3b7fd6834136d3efc8cc40a15eccbb562f498b67b69b9828e9`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📡️stdio/🏗️staging/🧪️tests/🟦️.ts` `8dbcc88beda187fd2a1ea89cae03439d1ac0bae017e2612146be787b057b4ef7`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📡️stdio/🏗️staging/🧪️tests/🧫️fixtures/snapshot.json` `40f1b7d627ba08034b971af83ed30208455a480be5af794eb38c8412c55d9606`

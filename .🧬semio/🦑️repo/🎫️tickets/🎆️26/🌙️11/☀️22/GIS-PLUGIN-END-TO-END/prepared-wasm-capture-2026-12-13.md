# Prepared Renderer WASM Capture

The prepared renderer's common produced-package callback now supplies the actual package inventory digests to the paid publisher. Its commit callback checks that the original source cut is still held, rechecks the live package and checks the cut again. This applies to Surface and Editor as well as other renderer rows using that exact callback. The existing final package and cut checks remain.

Flow's browser publication is a different operation: it combines selected produced files with transformed and newly generated files, so the complete native package inventory cannot be used unchanged for that output. It was left outside this change. Retained-cut reuse was also unchanged. This publication check binds staged bytes to the live producer inventory; it is not a new general source freshness receipt.

The language-neutral fixture covers Surface and Editor. The authored `bun:test` handshake test passed three cases on registered Node with a test-only hook mapping `bun:test` to `node:test`. An extracted check combining the actual prepared options helper and actual owned capture validation also passed for both packages, including staged mismatch preserving the previous destination. Its storage and capture ports were simulated. An Ajv fixture schema test was authored but not run while the dependency store was unavailable.

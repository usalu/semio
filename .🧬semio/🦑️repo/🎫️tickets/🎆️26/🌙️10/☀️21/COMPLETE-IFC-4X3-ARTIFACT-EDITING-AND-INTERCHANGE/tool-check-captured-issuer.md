# Tool-check captured issuer

The tool-check builder's literal TypeScript require is captured under the declaring builder module. Its former createRequire base was the checkout package.json, which has no corresponding TypeScript import edge. The builder now uses its own import.meta.url. The captured loader maps that URL to the original source location and enforces the same declared edge; loader admission is unchanged.

On this checkout, Node's native createRequire from both package.json and the builder resolves the same TypeScript entry: .cache/b/d/m/j/031f90bc45d3b2ee5558/node_modules/typescript/lib/typescript.js. This is checkout-specific evidence, not a guarantee for arbitrary nested installations.

The closure sites regression extracts the actual builder expression, captures a declaring module and installed TypeScript marker, and runs it through the real Bun captured loader. It also executes the previous package.json-based expression, checks its refusal, compares native source and manifest resolutions, and supplies a competing runtime package to test source-root custody.

Run 20261230T170033265Z-52294-dsr8v5 was cancelled after more than two minutes waiting for the host capacity reservation and did not execute. Run 20261230T170332798Z-58640-gjd8zq was also cancelled while queued. Focused managed Bun run 20261230T170542778Z-62805-qamp6p passed the paired regression (1 pass, 9 assertions). The old expression produced the structured require refusal with importer package.json, declaringImage true, declared false and targetImage false; the actual builder expression returned the checkout package. The first light invocation 20261230T170506714Z-61529-v0mu20 did not select the test because its path lacked ./; it was corrected. Capacity blocker g1-m18-1330 was reported.

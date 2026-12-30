# Graph host source test route

The registered renderer React owner test configuration includes the node-graph-hosts aggregator for long and exhaustive runs. Its playgroundFlowWasmDevStubPlugin explicitly selects source mode, routing the browser and host runtime to current source and the generated flow_core.js import to the declared development stub. The runtime tests inject MockFlowBridge exports, so the browser runtime takes the pre-instantiated exports path. This is a mock-backed source test, not a native Flow or WASM acceptance.

A ticket-only diagnostic runner reuses that same plugin and current source selection: graph-flow-source-vitest.ts for the focused case and graph-flow-source-all-vitest.ts for its complete aggregator. Run either with repo tools exec --light bun -- followed by the script path and the engine node-graph-hosts/🟦️.ts aggregator path. The focused case passed 1/1 with 25 skipped (receipt 20261228T134729702Z-78686-2g31l8); the full aggregator passed 26/26 (receipt 20261228T134756810Z-79317-gbfse2). These are diagnostic runner results, not registered project execution.

The named Testing Library fireEvent.lostPointerCapture helper does not exist in the shared test wrapper, and that wrapper is not callable. The graph test now dispatches a real bubbling lostpointercapture DOM event with pointerId 1; pointer cancellation and blur assertions remain in place. The initial focused invocation exposed the missing helper (receipt 20261228T134529592Z-75023-nd39gn).

The registered project dry run was refused before reaching its graph due to the missing repo scheduler generation receipts source (receipt 20261228T134322910Z-70730-ewv2ud). The test-file dry run did not select the nonstandard aggregator filename (receipt 20261228T134310471Z-70238-ud4oe2).

The fcd browser engine was produced for its pinned source cut; it does not prove identity with the current worktree. No supported cross-cut reattestation was found. Real current-source browser binding verification therefore needs its own admitted producer output for the current source, not a copied fcd artifact or the development stub. No native compiler or browser was run.

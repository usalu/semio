# Draw Persisted Rectangle Oracle

The ignored `unit_tests::canvas_laws::mcp_draw_persisted_rectangle_oracle` test in the Draw editor companion consumes one SDK journey's unique directory named by `SEMIO_DRAW_ORACLE_DIR`. The directory contains raw `before.pack`, `after.pack`, and `expect.json`, copied from the ticket's `draw-oracle.fixture.json`. The fixture expects exactly one new `shape` with `shapeKind` `rect`.

The test calls the actual Draw Pack decoder on both snapshots and the product layer flattener. It requires unique nonempty layer IDs in each snapshot, retains every baseline identity, requires a one-layer delta, and checks that the unique new identity belongs to a rectangle. A decode or identity failure refuses the assertion. This does not independently establish that other retained layer fields were unchanged.

When capacity is admitted, run `SEMIO_DRAW_ORACLE_DIR='<directory>' repo cargo --store=shared --configuration=release -- test -p semio-s-artifact-draw-drawing-editor-tests --lib unit_tests::canvas_laws::mcp_draw_persisted_rectangle_oracle -- --ignored --exact --nocapture`. The SDK journey must capture both actual Pack values for the same artifact and copy the semantic fixture before this test is run.

The decoder and traversal signatures and companion test mount were checked from source; the portable fixture was parsed and its values verified with the pinned Bun tool. No native compile or test was run while capacity was constrained, and no captured live SDK Pack pair was available during authoring; compilation and the full end-to-end semantic result remain unverified.

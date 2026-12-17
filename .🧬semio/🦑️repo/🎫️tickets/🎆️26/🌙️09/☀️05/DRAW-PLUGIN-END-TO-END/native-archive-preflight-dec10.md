# Native Draw Archive Preflight — 2026-12-10

Read-only source inspection; no build or test was started. Run the following from the Drawing workspace `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing` when the active component permits and storage has adequate headroom:

```sh
SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype --parallelism=1 -- test -p semio-s-artifact-draw-drawing-editor-tests --lib archive_load_tests -- --nocapture
SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype --parallelism=1 -- test -p semio-s-artifact-draw-drawing-editor-tests --lib unit_tests::canvas_laws::export_document_downloads -- --nocapture
SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype --parallelism=1 -- test -p semio-s-artifact-draw-drawing-editor-interaction-tests --lib panels::layers::tests::actual_nested_draw_panel_reconciles_across_virtualized_generations -- --exact --nocapture
```

The first selects all three current archive ingress laws: demo, edited Pack/SPR replay on reopen, and demo then blank replacement. The second selects the real PDF export and PNG/DXF/DWG download laws in the same editor companion. The third is the four-generation retained-panel fixture in the interaction companion; current source includes the test and its neutral JSON. The existing reproduction report documents that it has never been compiled or run and does not replicate every browser action or cancellation. The explicit test names and module paths were read from the live companion roots and test files. Exact Cargo commands are supported via the repo ingress; no successful execution is implied.

Each filter narrows execution but still compiles the full selected library test target and its dependency closure, including PDF dependencies. The previous retry exhausted storage while compiling PDF schema after reclamation, so another filtered invocation is not evidence that the disk problem is solved. Shared storage favors reuse of existing artifacts; isolated or fresh lanes can duplicate the closure and increase peak storage, while shared artifacts cannot guarantee a cache hit against changing source. The shallow repo cache status at 2026-12-10 reported the Rust image 13,441,007,616 bytes used of 27,916,238,848 capacity and 17,290,371,072 reclaimable host allocation; these figures are a point-in-time partition ledger, not guaranteed available growth or a measured test requirement. Do not evict an active lane or start the build during the component run.

The project listing had no sealed whole-workspace graph, and a repo exec search failed with an empty-plan schema error before the search ran. Source paths and module contents were inspected directly. No native test verdict was produced.

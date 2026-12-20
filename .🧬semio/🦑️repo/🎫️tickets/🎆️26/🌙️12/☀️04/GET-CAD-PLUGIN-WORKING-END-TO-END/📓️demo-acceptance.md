# CAD Demo Acceptance

The editor publishes `semio_s_artifact_cad_cad_examples::source()` as its document example. The editor's separate `demo-session` asset is a command-replay leaf, not the document offered by the example picker. Its current tests assert only text structure and do not establish replay execution. Its commands include `action=demo`, `exampleId=demo`, and `addObject`; no corresponding CAD command-replay consumer was found.

The existing `pane-smoke` test exercises loading the bundled CAD example, adding a node, undo, redo, and closing in each smoke language. This is stronger evidence for the document example than the demo-session text assertions; it does not itself verify browser rendering or interactive previews.

A `repo test-file` run for the pane-smoke Rust file returned no progress or result for roughly two minutes and was cancelled. No test verdict was obtained.

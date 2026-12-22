# Flow Deployment Catalog

The authored Play catalog includes Flow in Design, variant `flow`, with the curated `demo` example. The cached generated Flow playground session catalog identifies the flow plugin, React port 6016, wgpu port 6116, example `demo`, the Flow browser engine package, and no separate assets. Its plugin catalog records `semio:flow` as an isolated plugin consuming `flow.extension`, activated for `computation.flow` and `s.flow.flow`, and nine linked extensions: bim, brep, dictionary, draw, list, logic, math, primitive and text. Catalog membership alone does not establish that the components were installed or booted.

The authored demo DSL contains a number slider at 3, a `math.add` neuron and a preview, with wires `slider@number → add@a` and `add@sum → preview`. The browser acceptance fixture expects the `flow.play.main` surface, inserting `math.subtract`, and connecting slider `number` to its `a` or `b` input.

The prior decoder compile log's missing JSON fixtures and stale retirement calls have since been corrected in the live tree. A fresh exact retained-outcome test is queued for Cargo capacity; no current compile result is available yet.

The 17:48 retained-outcome test compilation failed on duplicate `advance_captured_into` definitions in the shared-root retained-clone implementation. Both definitions implemented the same receive path; one was removed, leaving the separate recovery path intact. A focused rerun was submitted after checking for overlapping decoder work.

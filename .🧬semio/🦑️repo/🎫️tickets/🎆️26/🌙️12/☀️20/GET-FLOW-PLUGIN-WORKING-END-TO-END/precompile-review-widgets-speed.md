# Pre-compile review: widget properties and speed

Read as the compiler would; Cargo was not run, so nothing here is proven to build.

## Definite errors
- None left in what was read; no file changed by this review.
- `artifact-nodes/Cargo.toml` had `gltf = { workspace = true }` without a `gltf` entry in `[workspace.dependencies]`, which stops the root workspace from loading. Another agent fixed it while this review was about to patch it; the manifest now pins `gltf` 1.4.1 itself (04:09, that file was still being edited).

## Checked
- `catalogue`, artifact-nodes `outputs`, `controls`, `ports`, `operators`, crate root, law tests; inspection and catalogue panels, terminology labels, app assembly; `AddWidget` and `CatalogueItem` literals carry `format`.
- `FlowGraphIndex` and its test, DAG projection, `sync_dag_display` and all callers, preview/export apply, node facts and names, main window, lane chunking.
- Repo-wide search: no other callers of the changed APIs in any other workspace.
- Index against the old code: first widget wins, wires stay in graph order, same raw port name for an unresolved end, cycle admission order invariant holds (Pearce-Kelly).
- Actions: `outputs::action` is only reached from `run_output` (the `flowRunOutput` command). Evaluation never calls it, and the action list does not contain `flowRunOutput`.
- TypeScript oracles: artifact-nodes 107, catalogue 3, graph-index 2, lane-chunks 5, all pass.

## Doubts
- `run_output`: `out.get(&edge.from.port).unwrap_or(out)`. A JSON export wired from a port the source no longer publishes (a removed cluster output `sum`) downloads the whole output dictionary instead of refusing.
- `run_output`: two wires into the same port of one output node build an object with duplicate keys.
- The Rust GLB law parsed the binary by hand when last read, while `gltf` stays a dev-dependency; check that the law reads the GLB with it again.
- `Cargo.lock` needs regenerating for the artifact-nodes dependencies.

## Not read
Artifact-nodes `host` and `ephemeral` (beyond the signatures used), `cycles`; neural engine, functions/calls, comments/frames; React and TypeScript sources; the second pass's board-engine changes (drag positions, proximity, overlays) beyond `fit_content_size`, `node_index` and `DagFrameWork`.

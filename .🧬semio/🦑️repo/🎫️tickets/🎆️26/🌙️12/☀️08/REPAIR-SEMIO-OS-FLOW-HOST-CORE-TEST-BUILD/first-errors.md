# 🩹 First Errors of `semio-os-flow-host-core` (tests)

Workspace `Cargo.toml`, revision `tree-20261224T0000`, checked on g1-m10 at 2026-12-24T03:26:34Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-os-flow-vcs -p semio-os-flow-mesh -p semio-os-flow-contract -p semio-os-flow -p semio-os-flow-artifact-nodes -p semio-os-flow-wasm-actions-b -p semio-os-flow-wasm-actions-a -p semio-os-flow-wasm -p semio-os-flow-wasm-domain -p semio-os-flow-drawing -p semio-os-flow-host-laws -p semio-os-flow-host-edits -p semio-os-flow-host-session -p semio-os-flow-host-invocation -p semio-os-flow-host-source -p semio-os-flow-host-read-authoring -p semio-os-flow-host-read -p semio-os-flow-host-receiving -p semio-os-flow-host -p semio-os-flow-host-preview-status -p semio-os-flow-host-core -p semio-os-flow-host-node-facts -p semio-os-flow-preview -p semio-os-flow-operators`

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/🧱️flow-host-model/../🌳️host-evaluation-history/⏪️undo-redo-history/🦀️.rs:105)

```text
error[E0004]: non-exhaustive patterns: `&DagGraphEdit::Insert { .. }`, `&DagGraphEdit::InsertWired { .. }` and `&DagGraphEdit::Delete { .. }` not covered
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/🧱️flow-host-model/../🌳️host-evaluation-history/⏪️undo-redo-history/🦀️.rs:105:19
    |
105 |             match edit {
    |                   ^^^^ patterns `&DagGraphEdit::Insert { .. }`, `&DagGraphEdit::InsertWired { .. }` and `&DagGraphEdit::Delete { .. }` not covered
    |
note: `DagGraphEdit` defined here
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/🔌️ports/➡️directed/🕸️dag/🗃️model/🔬️interaction-records-and-note-edit/🦀️.rs:173:1
    |
173 | pub enum DagGraphEdit {
    | ^^^^^^^^^^^^^^^^^^^^^
...
179 |     Insert { kind: String, neuron_kind: String, x: f64, y: f64 },
    |     ------ not covered
180 |     InsertWired { neuron_kind: String, x: f64, y: f64, node_id: String, port_id: String, direction: DagPortSide, new_port_id: Strin...
    |     ----------- not covered
181 |     Delete { node_ids: Vec<String>, synapse_ids: Vec<String> },
    |     ------ not covered
    = note: the matched value is of type `&DagGraphEdit`
help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern, a match arm with multiple or-patterns as shown, or multiple match arms
    |
119 ~                 dag::DagGraphEdit::InsertPort { .. } => {},
120 +                 &DagGraphEdit::Insert { .. } | &DagGraphEdit::InsertWired { .. } | &DagGraphEdit::Delete { .. } => todo!()
    |
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/🧱️flow-host-model/../🌳️host-evaluation-history/⏪️undo-redo-history/🦀️.rs:105)

```text
error[E0004]: non-exhaustive patterns: `&DagGraphEdit::Insert { .. }`, `&DagGraphEdit::InsertWired { .. }` and `&DagGraphEdit::Delete { .. }` not covered
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/🧱️flow-host-model/../🌳️host-evaluation-history/⏪️undo-redo-history/🦀️.rs:105:19
    |
105 |             match edit {
    |                   ^^^^ patterns `&DagGraphEdit::Insert { .. }`, `&DagGraphEdit::InsertWired { .. }` and `&DagGraphEdit::Delete { .. }` not covered
    |
note: `DagGraphEdit` defined here
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/🔌️ports/➡️directed/🕸️dag/🗃️model/🔬️interaction-records-and-note-edit/🦀️.rs:173:0
   ::: 🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/🔌️ports/➡️directed/🕸️dag/🗃️model/🔬️interaction-records-and-note-edit/🦀️.rs:179:4
    |
    = note: not covered
   ::: 🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/🔌️ports/➡️directed/🕸️dag/🗃️model/🔬️interaction-records-and-note-edit/🦀️.rs:180:4
    |
    = note: not covered
   ::: 🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/🔌️ports/➡️directed/🕸️dag/🗃️model/🔬️interaction-records-and-note-edit/🦀️.rs:181:4
    |
    = note: not covered
    = note: the matched value is of type `&DagGraphEdit`
help: ensure that all possible cases are being handled by adding a match arm with a wildcard pattern, a match arm with multiple or-patterns as shown, or multiple match arms
    |
119 ~                 dag::DagGraphEdit::InsertPort { .. } => {},
120 +                 &DagGraphEdit::Insert { .. } | &DagGraphEdit::InsertWired { .. } | &DagGraphEdit::Delete { .. } => todo!()
    |
```

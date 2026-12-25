# 🩹 First Errors of `semio-renderer-wgpu-program-bridge` (tests)

Workspace `Cargo.toml`, revision `stage-receive-only-20261225T080302-9670c0`, checked on g1-m20 at 2026-12-25T11:28:20Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-renderer-wgpu-doors -p semio-renderer-wgpu-frame-actions -p semio-renderer-wgpu-dock -p semio-renderer-wgpu-contracts -p semio-renderer-wgpu-shell-tests-docs-3 -p semio-renderer-wgpu-shell-tests-docs-1 -p semio-renderer-wgpu-shell-tests-docs-2 -p semio-renderer-wgpu-asset-decode -p semio-renderer-wgpu-kernel-runtime -p semio-renderer-wgpu-component -p semio-renderer-wgpu-scene-tables -p semio-renderer-wgpu-test-support -p semio-renderer-wgpu-fixtures -p semio-renderer-wgpu-shell-plugins -p semio-renderer-wgpu-scene-ink-tests -p semio-renderer-wgpu-engine-attach-tests -p semio-renderer-wgpu-frame-transaction -p semio-renderer-wgpu-ui-engine-tests -p semio-renderer-wgpu-shell-view-panels -p semio-renderer-wgpu-engine-attach-tests-2 -p semio-renderer-wgpu-shell-window-actions -p semio-renderer-wgpu-scene-render -p semio-renderer-wgpu-program-bridge -p semio-renderer-wgpu-pending-raster`

## Landings That Probably Broke It

- agent: stage-compute-3 (`stage-compute-3-20261225T021331-97f256`, 2026-12-25T02:13:31Z)

## Error 1 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🪢️program-bridge/../../../🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🔌️gateway-exchange/🦀️.rs:40)

```text
error[E0599]: no method named `head_edit_id` found for struct `HistoryPatch` in the current scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🪢️program-bridge/../../../🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🔌️gateway-exchange/🦀️.rs:40:114
   |
40 | ..."artifactId":artifact,"headEditId":patch.head_edit_id(),"cursor":patch.cursor.to_string()});
   |                                             ^^^^^^^^^^^^ method not found in `HistoryPatch`
```

## Error 2 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🪢️program-bridge/../../../🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🎫️transaction.rs:65)

```text
error[E0034]: multiple applicable items in scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🪢️program-bridge/../../../🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🎫️transaction.rs:65:33
    |
 65 | ...   let turn = self.program.transaction_turn(self.instance, &self.txn, TransactionPhase::Prepare, ops, origin, Vec::new()).await....
    |                               ^^^^^^^^^^^^^^^^ multiple `transaction_turn` found
    |
note: candidate #1 is defined in an impl for the type `program_bridge_entry::ProgramBridgeEntry`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🪢️program-bridge/../../../🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🌉️program-bridge-entry/🎛️handle-doors.rs:92:5
    |
 92 |     pub async fn transaction_turn(&self, instance_id: u32, txn_id: &str, phase: TransactionPhase, prepared_ops: Vec<Vec<u8>>, origin: Vec<u8>, prepared_child_ops: Vec<u8>) -> Result<TransactionTurn, ProgramFault> {
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
note: candidate #2 is defined in an impl for the type `program_bridge_entry::ProgramBridgeEntry`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🪢️program-bridge/../../../🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🌉️program-bridge-entry/🦀️.rs:738:5
    |
738 |     pub async fn transaction_turn(&self, instance_id: u32, txn: &str, phase: TransactionPhase, prepared_ops: Vec<Vec<u8>>, origin: Vec<u8>, prepared_child_ops: Vec<u8>) -> Result<TransactionTurn, ProgramFault> {
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

## Error 3 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🪢️program-bridge/../../../🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🎫️transaction.rs:75)

```text
error[E0034]: multiple applicable items in scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🪢️program-bridge/../../../🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🎫️transaction.rs:75:33
    |
 75 | ...   let turn = self.program.transaction_turn(self.instance, &self.txn, TransactionPhase::Commit, Vec::new(), Vec::new(), Vec::new...
    |                               ^^^^^^^^^^^^^^^^ multiple `transaction_turn` found
    |
note: candidate #1 is defined in an impl for the type `program_bridge_entry::ProgramBridgeEntry`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🪢️program-bridge/../../../🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🌉️program-bridge-entry/🎛️handle-doors.rs:92:5
    |
 92 |     pub async fn transaction_turn(&self, instance_id: u32, txn_id: &str, phase: TransactionPhase, prepared_ops: Vec<Vec<u8>>, origin: Vec<u8>, prepared_child_ops: Vec<u8>) -> Result<TransactionTurn, ProgramFault> {
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
note: candidate #2 is defined in an impl for the type `program_bridge_entry::ProgramBridgeEntry`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🪢️program-bridge/../../../🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🌉️program-bridge-entry/🦀️.rs:738:5
    |
738 |     pub async fn transaction_turn(&self, instance_id: u32, txn: &str, phase: TransactionPhase, prepared_ops: Vec<Vec<u8>>, origin: Vec<u8>, prepared_child_ops: Vec<u8>) -> Result<TransactionTurn, ProgramFault> {
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

## Error 4 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🪢️program-bridge/../../../🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🎫️transaction.rs:84)

```text
error[E0034]: multiple applicable items in scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🪢️program-bridge/../../../🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🎫️transaction.rs:84:33
    |
 84 | ...   let turn = self.program.transaction_turn(self.instance, &self.txn, TransactionPhase::Rollback, Vec::new(), Vec::new(), Vec::n...
    |                               ^^^^^^^^^^^^^^^^ multiple `transaction_turn` found
    |
note: candidate #1 is defined in an impl for the type `program_bridge_entry::ProgramBridgeEntry`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🪢️program-bridge/../../../🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🌉️program-bridge-entry/🎛️handle-doors.rs:92:5
    |
 92 |     pub async fn transaction_turn(&self, instance_id: u32, txn_id: &str, phase: TransactionPhase, prepared_ops: Vec<Vec<u8>>, origin: Vec<u8>, prepared_child_ops: Vec<u8>) -> Result<TransactionTurn, ProgramFault> {
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
note: candidate #2 is defined in an impl for the type `program_bridge_entry::ProgramBridgeEntry`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🪢️program-bridge/../../../🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🌉️program-bridge-entry/🦀️.rs:738:5
    |
738 |     pub async fn transaction_turn(&self, instance_id: u32, txn: &str, phase: TransactionPhase, prepared_ops: Vec<Vec<u8>>, origin: Vec<u8>, prepared_child_ops: Vec<u8>) -> Result<TransactionTurn, ProgramFault> {
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

## Error 5 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🪢️program-bridge/../../../🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🌉️program-bridge-entry/🎛️handle-doors.rs:92)

```text
error[E0592]: duplicate definitions with name `transaction_turn`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🪢️program-bridge/../../../🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🌉️program-bridge-entry/🎛️handle-doors.rs:92:5
    |
 92 |     pub async fn transaction_turn(&self, instance_id: u32, txn_id: &str, phase: TransactionPhase, prepared_ops: Vec<Vec<u8>>, origin: Vec<u8>, prepared_child_ops: Vec<u8>) -> Result<TransactionTurn, ProgramFault> {
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ duplicate definitions for `transaction_turn`
    |
   ::: 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🪢️program-bridge/../../../🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🌉️program-bridge-entry/🦀️.rs:738:5
    |
738 |     pub async fn transaction_turn(&self, instance_id: u32, txn: &str, phase: TransactionPhase, prepared_ops: Vec<Vec<u8>>, origin: Vec<u8>, prepared_child_ops: Vec<u8>) -> Result<TransactionTurn, ProgramFault> {
    |     ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- other definition for `transaction_turn`
```

## Error 6 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🪢️program-bridge/../../../🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🌉️program-bridge-entry/🦀️.rs:757)

```text
error[E0063]: missing field `operation` in initializer of `js_calls_and_operation_publications::OperationPublication`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🪢️program-bridge/../../../🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🌉️program-bridge-entry/🦀️.rs:757:34
    |
757 |                 .map(|operation| OperationPublication {
    |                                  ^^^^^^^^^^^^^^^^^^^^ missing `operation`
```

## Error 7 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🪢️program-bridge/../../../🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🔌️gateway-exchange/🦀️.rs:40)

```text
error[E0599]: no method named `head_edit_id` found for struct `HistoryPatch` in the current scope
  --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🪢️program-bridge/../../../🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🔌️gateway-exchange/🦀️.rs:40:114
   |
40 | ..."artifactId":artifact,"headEditId":patch.head_edit_id(),"cursor":patch.cursor.to_string()});
   |                                             ^^^^^^^^^^^^ method not found in `HistoryPatch`
```

## Error 8 (🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🪢️program-bridge/../../../🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🎫️transaction.rs:65)

```text
error[E0034]: multiple applicable items in scope
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🪢️program-bridge/../../../🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🎫️transaction.rs:65:33
    |
 65 | ...   let turn = self.program.transaction_turn(self.instance, &self.txn, TransactionPhase::Prepare, ops, origin, Vec::new()).await....
    |                               ^^^^^^^^^^^^^^^^ multiple `transaction_turn` found
    |
note: candidate #1 is defined in an impl for the type `program_bridge_entry::ProgramBridgeEntry`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🪢️program-bridge/../../../🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🌉️program-bridge-entry/🎛️handle-doors.rs:92:5
    |
 92 |     pub async fn transaction_turn(&self, instance_id: u32, txn_id: &str, phase: TransactionPhase, prepared_ops: Vec<Vec<u8>>, origin: Vec<u8>, prepared_child_ops: Vec<u8>) -> Result<TransactionTurn, ProgramFault> {
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
note: candidate #2 is defined in an impl for the type `program_bridge_entry::ProgramBridgeEntry`
   --> 🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🪢️program-bridge/../../../🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🌉️program-bridge-entry/🦀️.rs:738:5
    |
738 |     pub async fn transaction_turn(&self, instance_id: u32, txn: &str, phase: TransactionPhase, prepared_ops: Vec<Vec<u8>>, origin: Vec<u8>, prepared_child_ops: Vec<u8>) -> Result<TransactionTurn, ProgramFault> {
    |     ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
```

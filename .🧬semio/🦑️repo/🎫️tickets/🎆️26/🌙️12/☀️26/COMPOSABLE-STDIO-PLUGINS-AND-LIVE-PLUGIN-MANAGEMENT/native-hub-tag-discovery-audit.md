# Native Hub tagged plugin discovery

The WGPU Marketplace Hub refresh/list/group section and Hub action path are wasm-only (`Shell/.../🚶️session/⚙️settings-and-dock-persistence/🦀️.rs`, `🔀️actions/🎬️shell-actions/🎯️dispatch-action/🦀️.rs`). Native bulk actions instead select boot/broker catalogue, current residents and verified native Store entries. A native user cannot discover and bulk load previously unavailable Hub plugins by tag through ordinary Settings merely because the Hub serves an index.

The native Store supports list and verified SXT installation (`ProgramBridge/🎯️targets/🧊️wgpu/🧰️native-extension-store/🦀️.rs:346–357`), but its URL installer accepts only `file://` and explicitly refuses remote URLs. The Store refresh and exact roster publication can reconcile already-installed records; they do not supply remote discovery.

A native route needs authenticated scope/generation-bound Hub metadata, bounded verified native component plus descriptor/receipt acquisition into an owner-defined immutable generation, and group admission with exact scope, roster, dependencies, protection, cancellation and progress. Existing native execution-target module/lease admission may provide pieces, subject to verifying its scope and whether Hub exposes the needed native component; browser JS module bundles cannot simply substitute for native components. No new provider or authority is assumed.

Read-only source inspection; no builds or product edits.

## Existing native execution target

`Shell/.../📂️doc-open/📨️command-dispatch/🦀️.rs:20–67` acquires a Hub execution-target lease for a specific document, space and requested surface; it resolves matching local SHA, a verified `ExecutionTargetModuleStore` entry, or Hub bytes, with cancellation and progress. `ProgramBridge/.../🧰️document-render-plugin-install-and-native-loading/🦀️.rs:658–704` accepts the release component receipt and canonical semantic descriptor Pack, yielding a native `ProgramBridgeEntry` for component Wasm. The separate `load_leased_native_program` uses launcher `NativeModelLease` rather than Hub catalogue authority.

This path is a reusable artifact verification/store foundation, not a blanket Hub Marketplace grant: its existing authority is document/surface-scoped. A general group flow needs an explicitly issued catalogue scope and per-member native artifact authority, generation rechecks, and an actual native-component delivery endpoint. Browser JavaScript bundle delivery and SXT extension installation are different artifact contracts. Provider and route capability remain to be established.

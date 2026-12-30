# Fleet product adoption follow-up

The generic remote run operation declares a task and selected flags but no output artifact argument. Its action request has environment: [] and does not carry the caller build-tool setting; the worker log identifies the actual backend. Its returned result has status and bounded output and can adopt a named sealed graph generation, but generic run does not fetch a Surface package. The only catalogue operation declaring an output artifact argument is cargo build; raw Cargo output is not the tested wasm-bindgen browser product and its owned receipt.

Native Semio can publish and retrieve task action-cache entries by exact key, but it captures only declared workspace outputs. Surface declares its store receipt; the current Semio backend passes no restore callback to withStoreReceiptsV1. When a restored receipt names missing or changed local store content, the receipt verifier requests uncached task repair. The current Semio scheduler has no fleet receipt-payload publication hook. A remote task-cache hit therefore does not prove a reusable local Surface product.

Nx has a separate task-finish payload publisher and receipt restore callback for unguarded tasks. A successful exact Nx cache hit, successful prior CAS publication and reachable content service may restore a non-Rust receipt payload before repair. This is not a valid route for Surface wasm: remote-guard policy explicitly guards wasm until two-checkout byte-identity proof, Nx adds a machine-specific runtime input, and its finish hook omits guarded payload publication. No supported no-recompile Surface adoption is established by the queued fleet action alone.

For future Semio parity on unguarded tasks, factor the existing Nx fleet-content store plumbing into a tool-neutral owner; publish verified receipt content before remote action entry upload, and call the existing verified restore before receipt repair. Honor remoteGuardV1 on remote read, write and payload sharing; keep local caching, digest validation, finite timeouts, excluded Rust-store entries, and fallback to uncached repair for absent or corrupt content. Tests should exercise successful remote restore, unavailable/corrupt content repair, cancellation and no cross-machine sharing for guarded wasm. This does not authorize removal of the guard or prove that this remote action produced shareable bytes.

Read-only source inspection only; no external calls or changes to remote products.

Source paths relative to 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build:

- ⚙️operations/🔣️catalog.json: run remote arguments and cargo output declaration.
- 🌐️remote-execution/🚀️offload/🛰️remote-operation/🔌️client/🟦️.ts: action environment, result/artifact download and graph adoption.
- 🔧️tools/🐙️semio/🏁️scheduler/🟦️.ts and 🔧️tools/🐙️semio/🔌️backend/🟦️.ts: task-cache capture and receipt check without restore callback.
- 🧾️store-receipt/🟦️.ts and 🧾️store-receipt/☁️fleet-content/🟦️.ts: verification, repair and digest-checked non-Rust payload transfer.
- 🔧️tools/🧶️nx/🔌️backend/🟦️.ts and 🌐️remote-cache/🧶️nx/🏁️task-finish/🟦️.ts: Nx restore and publish hooks.
- 🧮️task-model/🛡️remote-guard/🧬️schema/🔣️.json and 🛡️remote-guard/🟦️.ts: wasm remote sharing guard.

# Archive release audit

The active target is `@semio-tech/framework-os-dev:build-shooting-react-release`; it builds the React browser variant. WGPU has a separate renderer package and browser build (`@semio-tech/framework-renderer-wgpu:generate-frame-worker`); inclusion in the React static release was not established.

The React shell uses `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/🫧️byte-files/🟦️.ts`, which imports the portable document archive carrier. Shooting implements `archive-byte-references-v1` in its Rust play app; the plugin instance adapter consumes that query. WGPU has separate `ProgramBridge/🎯️targets/🧊️wgpu/🧳️wasm-program-exchange/🦀️.rs` archive read, and native sync has its own document archive handling.

The WGPU and native paths were not tested or proven to carry the same portable archive; no claim of parity is warranted. If those products are in scope, follow up by tracing their save/open host operations against the same archive contract and testing a cross-renderer round trip with referenced bytes before changing either implementation.

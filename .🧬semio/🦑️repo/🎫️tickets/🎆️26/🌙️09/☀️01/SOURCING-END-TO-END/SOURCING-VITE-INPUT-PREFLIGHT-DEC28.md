# Sourcing release Vite artifact preflight

The current selected site engines are Surface and Editor, with baseline Graph retained by omission policy; Flow is omitted. The Vite release input contract additionally requires fonts and Canvas staging trees, plus the exact held local-site component/session group. The relevant engine producer targets are `@semio-tech/framework-surface-rs:wasm`, `@semio-tech/framework-editor-rs:wasm`, and `@semio-tech/framework-os-node-graph-rs:wasm` in release configuration. These names come from the engine owner catalogue and project metadata. Flow's browser-package target is not a selected input under this roster.

A read-only filesystem observation found the following release managed package directories and their `.semio-artifact.json` files, each listing the expected JS, Wasm and declarations with the matching Cargo wasm-package owner:

- Surface: `.cache/b/p/m/browser/release/wasm-packages/c31d3002bfa916304f57c297`.
- Editor: `.cache/b/p/m/browser/release/wasm-packages/901f7777ac37d0b41cc143fe`.
- Graph: `.cache/b/p/m/browser/release/wasm-packages/0eac234ec2c308c96333b196`.

This is a non-authoritative existence and manifest observation, not an owned artifact-reader freshness/provenance validation. The repo MCP has no artifact-read endpoint exposed in this session; no live held reader was acquired. Font and Canvas receipt availability was not established. The exact local-site session and protocol-28 component group must still complete and the managed Vite owner must validate the current inputs under its lease. Do not copy or manufacture artifacts based on these paths.

No build, browser or compiler was started.

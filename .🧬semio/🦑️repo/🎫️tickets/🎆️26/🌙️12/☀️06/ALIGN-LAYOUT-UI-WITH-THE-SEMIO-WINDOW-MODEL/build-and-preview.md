# Layout Build and Preview

- Rust project: `@semio-tech/layout-layout-rs` (`✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/📦️packages/🦀️rust/📋️project.json`). Its targets are build, check, test, verify-layout-window-ownership and verify-layout-document-contract.
- Editor crate: `semio-s-artifact-layout-layout-editor` (feature `testkit`).
- TypeScript package: `@semio-tech/layout-js`, target `test`.
- Focused commands:
  - `repo cargo --configuration=prototype -- check -p semio-s-artifact-layout-layout-editor`
  - `repo cargo --configuration=prototype -- test -p semio-s-artifact-layout-layout-editor`
  - `repo test-file <path>` and `repo typecheck <path>...`
- Playground (follows the raster pattern): `SEMIO_DEV_STALE_COMPONENT_POLICY=serve SEMIO_VITE_HMR=0 SEMIO_LANGUAGE=en repo ./📜️script.ts dev playground layout react prototype`.
- Descriptor: `repo capacity run --memory=10240 --jobs=1 -- repo ./📜️script.ts components describe layout --profile prototype --facet browser`.
- Tests: `editor/🧪️tests/🔬️unit`, `editor/🧪️tests/🧪️transform-tool-transactions`, plus `🧪️tests` folders per command and per panel.

# Draw Dev Serve Route (2026-12-07)

This is a read-only audit. Nothing was built or served.

## Chain

1. Run `sh draw-stage-26.sh <RUN>`. It prepares the supporting pieces and then activates Draw through `draw-native-dev.ts` with `DRAW_NATIVE_BUILD_MODE=prototype`.
2. Run the Wasm engine stages. These are `./📜️script.ts wasm` of `framework-surface-rs` and of `framework-editor-rs`, the same pattern as `DEV-WFC…/native-pipeline.sh`. Their logs must reach `"command":"wasm","stage":"complete"`.
3. Run `sh serve-draw-native.sh`, which is also the `.claude/launch.json` entry `draw-react-native` on port 6064. It only waits up to about 85 minutes for `draw-native-wasm-{surface,editor,node-graph}.log`. It does not build anything.

## Mismatch

`draw-native-serve-after-products.ts` waits on the stages `restore-wasm-surface` and `restore-wasm-editor`. The serve stage instead waits on `wasm-surface`, `wasm-editor` and `wasm-node-graph`, and nothing in the ticket folder produces those logs.

## Registered targets

No `repo run` target builds and serves the Draw dev app in one step. The closest targets are:
- `@semio-tech/framework-os-dev:activate-draw-react-dev`
- `prepare/activate-draw-react-prototype` in `🏢️semio-tech/🎡️play/📋️project.json`

## Artifacts

- `.cache/b/p/m/browser/prototype/modules/🖍️draw/` exists. Its receipt names Wasm `660b81744…`.
- No `774d8130…` or `b8816d9a…` `.wasm` file remains on disk. Those hashes appear only in ticket notes.
- `✏️s/🧑‍💻dev/🎭️variants/🖍️draw/` contains the Vite builder, the entry and the schema.

## Memory-heavy steps

- The component link of the Wasm, about 167 MB. Earlier runs estimated about 6 GB including the margin.
- The Wasm engine stages.

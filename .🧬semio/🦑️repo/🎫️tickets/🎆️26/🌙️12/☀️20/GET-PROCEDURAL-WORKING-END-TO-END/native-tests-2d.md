# Native checks and tests: 2D part of stack A

Source: stack A from `generation3d-next/apply-all.sh` (115 patches present; 99c-after-2d is listed but absent) applied to a scratch copy with `patch -F0`, no rejects (2026-12-23), over the live tree. Nothing was compiled or run. Run every command from the repository root, after A is applied; `one-local-cargo.py` hands in a job and prints its number (`wait <number>` for the result; the runner is `run`).

## Prerequisites (in this order)

1. Apply: `sh ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/generation3d-next/apply-all.sh"` (from the root).
2. Lock refresh: `python3 -I ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/bridge-crates.py" .` only if another machine's crate is missing, then `".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/refresh-locks.sh" <minutes>`. Needed for new edges (diagnostic notices, resvg, hayro, drawing-readback dev-dependencies, dxf/semio import crates in generation2d io, node-graph-edit). Remove bridges before publication (`bridge-crates.py . remove`).
3. Record-spec JSON (`DrawPaint` changed): `SEMIO_RECORD_SPEC_WRITE=1 repo cargo --store=shared --configuration=prototype -- test --manifest-path "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/Cargo.toml" -p semio-s-artifact-stdio-semio --test record_spec_law -- --nocapture`, write the drawing document to `…/🖊️drawing/🧬️schema/📸️snapshot/🗺️record-spec/🔣️.json` and restore its `annotations`. The queued runner does not forward the variable.
4. Binary pack fixtures: `…/✉️base/📚️examples/🖍️sketch/🖼️assets/🎒️.pack.semio` and `…/🖊️mutate-semio-drawing/🎒️.pack.semio`.
5. Repackage: `repo run @semio-tech/flow-extension-draw-rust:package` (ships `readScene`, `draw.io.scene`, new operators), likewise `flow-extension-brep-rust`, `flow-extension-list-rust`, `flow-extension-bim-rust`; then regenerate the draw and generation2d descriptors and rebuild the canvas wasm.

## Compile checks (smallest first)

C1. Framework foundations (value/decode, live 2D-ticket recovery)
```sh
python3 ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/one-local-cargo.py" check "🧰️framework" -p semio-framework-value-native-decoding-loan -p semio-framework-value-retained-clone -p semio-framework-value-snapshot-projection -p semio-framework-value-native-schema-engine -p semio-framework-value-native-decoding-tests -p semio-framework-canvas-font-assets --tests
```
C2. Framework 2D, kernel, job receiving
```sh
python3 ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/one-local-cargo.py" check "🧰️framework" -p semio-framework-2d-regions -p semio-framework-2d -p semio-framework-kernel-history -p semio-framework-job-receiving -p semio-framework-kernel-media-jobs -p semio-framework-kernel --tests
```
C3. Flow drawing kernel, DSL, plugin ABI
```sh
python3 ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/one-local-cargo.py" check . -p semio-os-kernel-dsl-derive-expand -p semio-os-flow-drawing -p semio-os-store-text-io -p semio-plugin-abi -p semio-plugin -p semio-plugin-instance-commands --tests
```
C4. Flow engine, host, preview, node graph, MCP runtime
```sh
python3 ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/one-local-cargo.py" check . -p semio-os-flow-vcs -p semio-os-flow-operators -p semio-os-flow-host-node-facts -p semio-os-node-graph -p semio-os-node-graph-component -p semio-os-flow-host-core -p semio-os-flow-host-session -p semio-os-flow-host -p semio-os-mcp-plugin-runtime -p semio-os-flow -p semio-os-flow-preview -p semio-os-flow-wasm --tests
```
C5. DWG geometry and snapshot
```sh
python3 ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/one-local-cargo.py" check "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg" -p semio-s-artifact-stdio-dwg-geometry -p semio-s-artifact-stdio-dwg-snapshot --tests
```
C6. Layout
```sh
python3 ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/one-local-cargo.py" check "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout" -p semio-s-artifact-layout-layout-diff -p semio-s-artifact-layout-layout-mutations -p semio-s-artifact-layout-layout-io --tests
```
C7. Semio drawing crates
```sh
python3 ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/one-local-cargo.py" check "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio" -p semio-s-artifact-stdio-semio-drawing-svg-export -p semio-s-artifact-stdio-semio-drawing-png-export -p semio-s-artifact-stdio-semio-drawing-import -p semio-s-artifact-stdio-semio-drawing-export -p semio-s-artifact-stdio-semio-drawing-pdf-export -p semio-s-artifact-stdio-semio-drawing-binary -p semio-s-artifact-stdio-semio-drawing-snapshot -p semio-s-artifact-stdio-semio-drawing -p semio-s-artifact-stdio-semio-drawing-schema -p semio-s-artifact-stdio-semio-drawing-mut-family-2 -p semio-s-artifact-stdio-semio-drawing-inferences -p semio-s-artifact-stdio-semio-drawing-editor -p semio-s-artifact-stdio-semio-drawing-io -p semio-s-artifact-stdio-semio-base-examples -p semio-s-artifact-stdio-semio-mesh-export -p semio-s-artifact-stdio-semio-sqlite-laws-1 -p semio-s-artifact-stdio-semio --tests
```
C8. Draw flow extension
```sh
python3 ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/one-local-cargo.py" check "✏️s/🔌️plugins/🌊️flow/🧩️extensions/🖍️draw" -p semio-s-plugin-flow-draw -p semio-s-plugin-flow-draw-component --tests
```
C9. List extension
```sh
python3 ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/one-local-cargo.py" check "✏️s/🔌️plugins/🌊️flow/🧩️extensions/📃️list" -p semio-s-plugin-flow-list -p semio-s-plugin-flow-list-component --tests
```
C10. BIM extension
```sh
python3 ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/one-local-cargo.py" check "✏️s/🔌️plugins/🌊️flow/🧩️extensions/🏗️bim" -p semio-s-plugin-flow-bim -p semio-s-plugin-flow-bim-component --tests
```
C11. BREP extension (translations only)
```sh
python3 ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/one-local-cargo.py" check "✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep" -p semio-s-plugin-flow-brep --tests
```
C12. Draw artifact
```sh
python3 ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/one-local-cargo.py" check "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing" -p semio-s-artifact-draw-drawing-mutations -p semio-s-artifact-draw-drawing-write -p semio-s-artifact-draw-drawing -p semio-s-artifact-draw-drawing-editor --tests
```
C13. wgpu renderer
```sh
python3 ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/one-local-cargo.py" check . -p semio-renderer-wgpu-shell-surfaces -p semio-renderer-wgpu-shell-window-actions -p semio-renderer-wgpu-shell-pointer -p semio-renderer-wgpu-app-runtime -p semio-renderer-wgpu-shell-tests-docs-3 --tests
```
C14. Note
```sh
python3 ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/one-local-cargo.py" check "✏️s/🔌️plugins/🗒️note/🗿️artifacts/🗒️note" -p semio-s-artifact-note-note-v1 --tests
```
C15. Shooting (inferences + caller)
```sh
python3 ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/one-local-cargo.py" check "✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting" -p semio-s-artifact-shooting-shooting-inferences -p semio-s-artifact-shooting-shooting --tests
```
C16. GIS (snapshot + caller)
```sh
python3 ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/one-local-cargo.py" check "✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap" -p semio-s-artifact-gis-gismap-snapshot -p semio-s-artifact-gis-gismap --tests
```
C17. Raster
```sh
python3 ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/one-local-cargo.py" check "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster" -p semio-s-artifact-raster-raster-io-formats --tests
```
C18. Flow artifact
```sh
python3 ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/one-local-cargo.py" check "✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow" -p semio-s-artifact-flow-flow-editor-retained -p semio-s-artifact-flow-flow-editor -p semio-s-artifact-flow-flow-viewer --tests
```
C19. generation2d
```sh
python3 ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/one-local-cargo.py" check "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d" -p semio-s-artifact-procedural-2d-model -p semio-s-artifact-procedural-2d-preview-eval -p semio-s-artifact-procedural-2d-editor-panels -p semio-s-artifact-procedural-2d-io-text -p semio-s-artifact-procedural-2d-viewer -p semio-s-artifact-procedural-2d-mode-edit -p semio-s-artifact-procedural-2d-mode-generate -p semio-s-artifact-procedural-2d-node-graph-edit -p semio-s-artifact-procedural-2d-editor-commands -p semio-s-artifact-procedural-2d-io -p semio-s-artifact-procedural-2d-svg-publication -p semio-s-artifact-procedural-2d-editor -p semio-s-artifact-procedural-generation2d -p semio-s-artifact-procedural-generation2d-pdf-export --tests
```
C20. generation3d (touched by 2d:07/08)
```sh
python3 ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/one-local-cargo.py" check "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d" -p semio-s-artifact-procedural-3d-mode-edit -p semio-s-artifact-procedural-3d-editor-panels -p semio-s-artifact-procedural-3d-node-graph-edit -p semio-s-artifact-procedural-3d-preview-eval -p semio-s-artifact-procedural-generation3d --tests
```
C21. GIS dev services
```sh
python3 ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/one-local-cargo.py" check "✏️s/🧑‍💻dev/🎭️variants/🌍️gis/💡️services" -p semio-s-dev-gis-services --tests
```
C22. caller only: puzzle 2d
```sh
python3 ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/one-local-cargo.py" check "✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d" -p semio-s-artifact-puzzle-2d --tests
```
C23. caller only: puzzle 5d
```sh
python3 ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/one-local-cargo.py" check "✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d" -p semio-s-artifact-puzzle-5d --tests
```
C24. caller only: animate
```sh
python3 ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/one-local-cargo.py" check "✏️s/🔌️plugins/🎞️animate/🗿️artifacts/🎬️presentation" -p semio-s-artifact-animate-presentation --tests
```
C25. caller only: cad io
```sh
python3 ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/one-local-cargo.py" check "✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad" -p semio-s-artifact-cad-cad-io --tests
```
C26. caller only: lowpoly io
```sh
python3 ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/one-local-cargo.py" check "✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly" -p semio-s-artifact-lowpoly-lowpoly-io --tests
```
C27. caller only: BIM spaces (offset_regions)
```sh
python3 ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/one-local-cargo.py" check "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model" -p semio-s-artifact-bim-model-spaces --tests
```
C28. caller only: procedural bridge
```sh
python3 ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/one-local-cargo.py" check "✏️s/🔌️plugins/🌀️procedural/🏭️bridge" -p semio-procedural-mutation-bridge --tests
```
C29. Hub procedural
```sh
python3 ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/one-local-cargo.py" check "🌎️hub" -p semio-hub-procedural -p semio-hub-procedural-generation2d-editor-app -p semio-hub-procedural-generation2d-viewer-app --tests
```
C30. Composition laws
```sh
python3 ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/one-local-cargo.py" check "✏️s/🧑‍💻dev/🧩️composition" -p semio-s-composition-laws --tests
```

## Tests (smallest first)

T1. Framework foundations (value/decode, live 2D-ticket recovery): **220 tests** — framework-value-retained-clone 54, framework-value-snapshot-projection 25, framework-value-native-schema-engine 4, framework-value-native-decoding-tests 137
```sh
python3 ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/one-local-cargo.py" test "🧰️framework" -p semio-framework-value-retained-clone -p semio-framework-value-snapshot-projection -p semio-framework-value-native-schema-engine -p semio-framework-value-native-decoding-tests
```
T2. Framework 2D, kernel, job receiving: **90 tests** — framework-2d-regions 10, framework-kernel-history 15, framework-job-receiving 16, framework-kernel-media-jobs 2, framework-kernel 47
```sh
python3 ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/one-local-cargo.py" test "🧰️framework" -p semio-framework-2d-regions -p semio-framework-kernel-history -p semio-framework-job-receiving -p semio-framework-kernel-media-jobs -p semio-framework-kernel
```
T3. Flow drawing kernel, DSL, plugin ABI: **121 tests** — os-kernel-dsl-derive-expand 27, os-flow-drawing 84, plugin-abi 8, plugin-instance-commands 2
```sh
python3 ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/one-local-cargo.py" test . -p semio-os-kernel-dsl-derive-expand -p semio-os-flow-drawing -p semio-plugin-abi -p semio-plugin-instance-commands
```
T4. Flow engine, host, preview, node graph, MCP runtime: **285 tests** (+1 ignored) — os-flow-vcs 5, os-flow-operators 17, os-flow-host-node-facts 2, os-node-graph 58, os-flow-host-core 8, os-flow-host-session 2, os-flow-host 157, os-mcp-plugin-runtime 17, os-flow 9, os-flow-preview 10
```sh
python3 ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/one-local-cargo.py" test . -p semio-os-flow-vcs -p semio-os-flow-operators -p semio-os-flow-host-node-facts -p semio-os-node-graph -p semio-os-flow-host-core -p semio-os-flow-host-session -p semio-os-flow-host -p semio-os-mcp-plugin-runtime -p semio-os-flow -p semio-os-flow-preview
```
T5. Layout: **141 tests** — layout-layout-diff 23, layout-layout-mutations 74, layout-layout-io 44
```sh
python3 ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/one-local-cargo.py" test "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout" -p semio-s-artifact-layout-layout-diff -p semio-s-artifact-layout-layout-mutations -p semio-s-artifact-layout-layout-io
```
T6. Semio drawing crates: **342 tests** — stdio-drawing-svg-export 7, stdio-drawing-import 12, stdio-drawing-export 31, stdio-drawing-pdf-export 6, stdio-drawing-binary 121, stdio-drawing 8, stdio-drawing-schema 6, stdio-drawing-mut-family-2 10, stdio-drawing-inferences 5, stdio-drawing-editor 33, stdio-drawing-io 11, stdio-base-examples 15, stdio-mesh-export 21, stdio-sqlite-laws-1 56
```sh
python3 ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/one-local-cargo.py" test "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio" -p semio-s-artifact-stdio-semio-drawing-svg-export -p semio-s-artifact-stdio-semio-drawing-import -p semio-s-artifact-stdio-semio-drawing-export -p semio-s-artifact-stdio-semio-drawing-pdf-export -p semio-s-artifact-stdio-semio-drawing-binary -p semio-s-artifact-stdio-semio-drawing -p semio-s-artifact-stdio-semio-drawing-schema -p semio-s-artifact-stdio-semio-drawing-mut-family-2 -p semio-s-artifact-stdio-semio-drawing-inferences -p semio-s-artifact-stdio-semio-drawing-editor -p semio-s-artifact-stdio-semio-drawing-io -p semio-s-artifact-stdio-semio-base-examples -p semio-s-artifact-stdio-semio-mesh-export -p semio-s-artifact-stdio-semio-sqlite-laws-1
```
T7. Record-spec law: **1 tests** — stdio-semio 1
```sh
python3 ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/one-local-cargo.py" test "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio" -p semio-s-artifact-stdio-semio --test record_spec_law
```
T8. Draw flow extension: **37 tests** — s-plugin-flow-draw 37
```sh
python3 ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/one-local-cargo.py" test "✏️s/🔌️plugins/🌊️flow/🧩️extensions/🖍️draw" -p semio-s-plugin-flow-draw
```
T9. List extension: **9 tests** — s-plugin-flow-list 9
```sh
python3 ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/one-local-cargo.py" test "✏️s/🔌️plugins/🌊️flow/🧩️extensions/📃️list" -p semio-s-plugin-flow-list
```
T10. BIM extension: **8 tests** — s-plugin-flow-bim 8
```sh
python3 ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/one-local-cargo.py" test "✏️s/🔌️plugins/🌊️flow/🧩️extensions/🏗️bim" -p semio-s-plugin-flow-bim
```
T11. BREP extension (translations only): **3 tests** — s-plugin-flow-brep 3
```sh
python3 ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/one-local-cargo.py" test "✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep" -p semio-s-plugin-flow-brep
```
T12. Draw artifact: **64 tests** — draw-drawing-mutations 38, draw-drawing-write 26
```sh
python3 ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/one-local-cargo.py" test "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing" -p semio-s-artifact-draw-drawing-mutations -p semio-s-artifact-draw-drawing-write
```
T13. wgpu renderer: **72 tests** — renderer-wgpu-shell-surfaces 1, renderer-wgpu-shell-window-actions 5, renderer-wgpu-shell-pointer 1, renderer-wgpu-app-runtime 2, renderer-wgpu-shell-tests-docs-3 63
```sh
python3 ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/one-local-cargo.py" test . -p semio-renderer-wgpu-shell-surfaces -p semio-renderer-wgpu-shell-window-actions -p semio-renderer-wgpu-shell-pointer -p semio-renderer-wgpu-app-runtime -p semio-renderer-wgpu-shell-tests-docs-3
```
T14. Note: **15 tests** — note-note-v1 15
```sh
python3 ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/one-local-cargo.py" test "✏️s/🔌️plugins/🗒️note/🗿️artifacts/🗒️note" -p semio-s-artifact-note-note-v1
```
T15. Shooting (inferences + caller): **4 tests** — shooting-shooting-inferences 4
```sh
python3 ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/one-local-cargo.py" test "✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting" -p semio-s-artifact-shooting-shooting-inferences
```
T16. GIS (snapshot + caller): **6 tests** — gis-gismap-snapshot 6
```sh
python3 ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/one-local-cargo.py" test "✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap" -p semio-s-artifact-gis-gismap-snapshot
```
T17. Raster: **9 tests** — raster-raster-io-formats 9
```sh
python3 ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/one-local-cargo.py" test "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster" -p semio-s-artifact-raster-raster-io-formats
```
T18. Flow artifact: **13 tests** — flow-flow-editor-retained 10, flow-flow-editor 3
```sh
python3 ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/one-local-cargo.py" test "✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow" -p semio-s-artifact-flow-flow-editor-retained -p semio-s-artifact-flow-flow-editor
```
T19. generation2d: **181 tests** — procedural-2d-model 11, procedural-2d-preview-eval 23, procedural-2d-io-text 16, procedural-2d-viewer 11, procedural-2d-mode-edit 3, procedural-2d-editor-commands 1, procedural-2d-io 12, procedural-2d-svg-publication 4, procedural-2d-editor 100
```sh
python3 ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/one-local-cargo.py" test "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d" -p semio-s-artifact-procedural-2d-model -p semio-s-artifact-procedural-2d-preview-eval -p semio-s-artifact-procedural-2d-io-text -p semio-s-artifact-procedural-2d-viewer -p semio-s-artifact-procedural-2d-mode-edit -p semio-s-artifact-procedural-2d-editor-commands -p semio-s-artifact-procedural-2d-io -p semio-s-artifact-procedural-2d-svg-publication -p semio-s-artifact-procedural-2d-editor
```
T20. generation3d (touched by 2d:07/08): **202 tests** — procedural-3d-mode-edit 5, procedural-3d-editor-panels 30, procedural-generation3d 167
```sh
python3 ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/one-local-cargo.py" test "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d" -p semio-s-artifact-procedural-3d-mode-edit -p semio-s-artifact-procedural-3d-editor-panels -p semio-s-artifact-procedural-generation3d
```
T21. GIS dev services: **2 tests** — s-dev-gis-services 2
```sh
python3 ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/one-local-cargo.py" test "✏️s/🧑‍💻dev/🎭️variants/🌍️gis/💡️services" -p semio-s-dev-gis-services
```
T22. Hub procedural: **14 tests** — hub-procedural 14
```sh
python3 ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/one-local-cargo.py" test "🌎️hub" -p semio-hub-procedural
```
T23. Composition laws: **6 tests** — s-composition-laws 6
```sh
python3 ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/one-local-cargo.py" test "✏️s/🧑‍💻dev/🧩️composition" -p semio-s-composition-laws --test generation2d-mounted-viewer --test generation2d-mounted-svg --test generation2d-mounted-text --test generation2d-example-export
```

**Total expected: 1845 tests passing or failing, 1 ignored, in 23 test commands.**

## Expected failures until a prerequisite is done

- `semio-s-plugin-flow-draw`: `packaged_descriptor_carries_the_registry_manifest` (step 5).
- `semio-s-artifact-procedural-3d-editor-panels`: `inspector_registered_analysis_actions_bind_current_source_and_refuse_stale_outputs` reads a packaged component descriptor; may fail before step 5.
- Descriptor/manifest laws of list, bim, brep and the generation2d editor (patches 08, 16, 17) may fail before step 5; 08 also shows an operator id where a translation is missing, so older name expectations can fail.
- `record_spec_law` `committed_record_specs_equal_the_derived_record_specs` (step 3).
- `…-drawing-io` `fixture_honesty_law` and `…-base-examples` pack laws (step 4).
- Before step 2: `--locked` or resolution errors; `one-local-cargo.py` re-resolves a lock only for some of them.
- `drawing-readback` and the `export/drawing-import` pixel comparisons have never run; treat a first failure as real, not expected.

## Not covered

- Orphaned test files that no package mounts, so they are never compiled: `flow/🖍️drawing/🔐️scene-read/🧪️tests/🦀️rectangle.rs`, `…/🔐️scene-read/📝️text/🧪️tests/🦀️.rs`, `value/🛬️decode/🧳️owned/🧩️record/🔎️schema/🔀️variant/🦀️.rs` (live source, not mounted).
- `99-remove-readtext.patch` is not part of A (apply after the first green check; re-count then). `flow:` patches are not `2d:` and are not counted separately.
- TypeScript laws, Python laws and the browser journeys are not listed.
- GIS dxf/dwg export leaves and other transitive users compile through the caller checks only; their tests are not listed.

## How counted

A script followed each package's lib, bin and `[[test]]` roots through `mod`, `#[path]` and `include!` in the patched tree, with default features and `cfg` evaluated for `test` on macOS arm64, and counted functions under `#[test]`, `#[…::test]` and `#[…async_test]`; `#[ignore]`d ones are listed apart. Added for local generator macros, and for `history_edit_acceptance_law!` (5 each) and `tuple_cursor_engine!` (1). Targets with `test = false` and doctests are not counted. Features unified by testing several packages at once could add gated tests. For composition laws only the four `generation2d-*` targets are selected.

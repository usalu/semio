# Surface package smoke

After the managed Surface publication is complete and its wasm SHA-256 is independently verified, run from the repository root:

```sh
repo tools exec --light bun -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-FLOW-PLUGIN-WORKING-END-TO-END/site/surface-package-smoke.ts' VERIFIED_SURFACE_WASM_SHA256
```

The test checks the canonical receipt owner and supplied WASM digest, initializes the actual generated bindings, constructs RasterSession, and applies the same centered negative wheel input covered by paint's native wheel_screen_changes_zoom_toward_cursor test. It asserts the JSON camera zoom increases, frees the session, and verifies the JS, WASM and receipt bytes are unchanged during the check. The production Paint2dHost obtains RasterSession via WasmSessionLoader. Its default GPU session has no canvas or surface, and resize_surface only resizes an attached backend.

A missing-digest invocation was verified to fail closed (20261228T040618509Z-65003-p1nked). As of 20261228T040538338Z-63051-94repu the Surface receipt was absent; the package interaction has not yet been executed. This is a package-level interactive state smoke and does not verify canvas attachment, WebGPU, rendered pixels, actual Flow preview routing, or the full candidate's browser acceptance. It complements those tests rather than replacing them.

## Canonical release execution

The Surface producer published the managed package at 04:11:44 UTC. Independent WebAssembly and manifest verification established SHA-256 `e2c3a26ac16f1fd8a07e19172a0ec81c47ee3154dd6acf260fb6b3cb80b039be`. The real receipt-pinned RasterSession smoke passed, centered at x/y 0 and zooming from 1.0 to 1.1 without package-byte changes (`20261228T041159024Z-82583-ybc1qv`, `20261228T041207830Z-83087-cmfcbv`). This confirms interactive camera state in the published runtime.

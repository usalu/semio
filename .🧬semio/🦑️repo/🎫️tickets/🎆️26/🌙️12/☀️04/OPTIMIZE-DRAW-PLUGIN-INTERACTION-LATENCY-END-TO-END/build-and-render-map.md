# Guest Build Profile and Render Path Map (2026-12-04)

Read-only exploration.

## Build profile of the draw guest
- Profile settings live in the schema `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/🧬️schema/🔣️.json` (lines ≈426–560); `renderCargoProfileConfigurationV1` (`.../🦀️profile/🟦️.ts`) emits `--config profile.<mode>.*`. Real Cargo profiles are `prototype`/`release`; `wasm-prototype` is a label.
- The draw guest `semio-hub-draw-component` is built for `wasm32-wasip2` with role `component`: `prototype-component` = opt-level `s`, debug 0, codegen-units 16, incremental off, thin LTO; `component-lean` (draw is listed, schema line ≈429) turns LTO off. debug-assertions and overflow-checks are on in prototype.
- Overrides: the `runtime` group (`.../📋️constraints/🔣️.json`) sets 38 wasm rows to opt-level 2 and 69 native rows to opt-level 3. Draw crates, 2d geometry, value ledger and job crates have no override.
- Dev defaults to `SEMIO_BUILD_MODE=prototype` (`.cargo/config.toml`).
- Browser execution: jco 1.34.0 transpile with JSPI (`🌐️browser-bundle/📜️script.ts:398,485`); no wasmtime fuel metering in the browser; `consume_fuel` is the framework's logical budget.

## Render path
- Viewer canvas (`.../👁️viewer/🎭️modes/👁️view/🪟️windows/🖼️canvas/🦀️.rs` ≈L84–107): `render_with_camera` rebuilds every record via `view::nodes(plan)` on each call; no caching.
- Paint is incremental via `reuse_lookup`, `advance_reusing`, `adopt_reused`.
- `vello_scene()` (`🖼️canvas/🎬️scene/🖌️renderer/🎬️scene-and-retirement/🦀️.rs` L266–272) replays all commands into a new Scene every frame; `render_frame` (`🖼️canvas/🎬️scene/🖥️gpu-session/🦀️.rs` L68) renders every time; `renderFrame` (`🗺️surface/🎨️paint/🌐️wasm-session/🦀️.rs` L93) renders unconditionally — no dirty gate seen.

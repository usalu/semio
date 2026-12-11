# WGPU Browser Grid Keyboard Bridge

The native accessibility projection now emits the optional `keyboardGrid` boolean only for an interactive opted-in World3d scene and publishes its keyboard shortcuts. The browser mirror uses that bit to forward grid navigation, Enter, Space and modifier chords to the existing native keyboard route. Grid Tab follows the shell route; when the native focus owner releases the grid, browser focus returns to the canvas. Ordinary mirrored buttons and unmarked application nodes retain their normal DOM activation and Tab behavior. A shared JSON fixture drives the DOM regression through Testing Library user-event.

The keyboard scope suite passed 48/48. The focused case was first observed failing on Tab before the fix. The complete passing invocation was:

```sh
SEMIO_TEST_LEVEL=long SEMIO_VITEST_POLICY='{"version":1,"cwd":"/Users/ueli/Documents/semio","toolPath":"/usr/bin/true","runtime":"node","coverageRuntime":"node","cacheRoot":"/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END/🗑️generated/vitest-cache","coverageDirectory":"/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END/🗑️generated/coverage","budgetMs":300000,"maxWorkers":1}' repo tools exec --light vitest -- run --config '🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/⚛️react/🧪️tests/🎚️config/🟦️.ts' '🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/⌨️browser-keyboard-scope/🟦️.ts'
```

The `toolPath` policy field was only validated by the Vite config; the actual Vitest executable came from `repo tools exec`. The managed `repo test-file` call timed out after 300 seconds. A repository dry route for `ui/🧪️tests/🔬️targets-wgpu-accessibility-projection/🦀️.rs` resolves to `repo cargo --store=shared --configuration=prototype -- test -p semio-ui-wgpu-hosting --lib`. The pinned Rust parser accepted nine modified projection and constructor files; no Rust typecheck or WGPU build ran. The ticket-only smoke draft now finds retained focus through the explicit `keyboardGrid` accessibility marker and checks the first and last semantic IDs. TypeScript transpilation reports zero syntax errors; it has not been run against a live WGPU session, and its Pool row and surface-to-window assumptions remain unverified.

`repo capacity status` reported hard host disk pressure around 9.36 GB free while automatic cache collection was running; the Rust image reported soft pressure. Existing compiler lanes contain old WGPU crate hit/publish records, but they do not prove a cache hit for these edited sources. The shared-store Cargo route can reuse matching unit cache entries; a current-cut focused Cargo run is required to establish actual reuse and test behavior.

The local unit-log inventory last records `semio_renderer_wgpu_shell_tests_input_1` published on 2026-11-22 and `semio_ui_wgpu_events_focus`, `semio_renderer_wgpu_engine_board`, and `semio_renderer_wgpu_ui_engine` published around 2026-12-07 18:09–18:10 UTC. These are historical cache entries, not evidence of present-day matching keys, retained artifacts, or a runnable current-cut WGPU renderer. The exact focused native route is the package-root Cargo test command recorded in `wgpu-grid-keyboard-parity-2026-12-10.md`; the shared store avoids a deliberately fresh lane but may still compile changed units.

The shared fixture also verifies Shift+Tab and a non-grid `application` advertising the same shortcuts; only the explicit `keyboardGrid` bit changes routing. The full 48-test suite was rerun successfully after those assertions. The projection guard was parsed again successfully after excluding hidden and disabled scenes. The smoke draft still does not establish a trusted input ledger, a full artifact roster, or a live accessibility-reader result.

## Files Changed

- `🧰️framework/🔨️modules/🖱️ui/🧬️contract/♿️accessibility/🦀️.rs`
- `🧰️framework/🔨️modules/🖱️ui/🧬️contract/🖼️presentation/♿️accessibility/🟦️.ts`
- `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/♿️accessibility/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/♿️accessibility-mirror/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/⌨️browser-keyboard-scope/🟦️.ts`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🧫️fixtures/⌨️browser-keyboard-scope/🔣️.json`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧪️tests/🔬️wgpu-ui-command-wiring/🧩️accepted-control-publications/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🗨️view-overlays/🎨️theme-file-import-and-accessibility/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🪀️view-panels/🎨️theme-file-import-and-accessibility/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/🔬️introspection/📤️editor-accessibility-frame-stats-and-exports/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/🔬️introspection/🩹️map-unavailable-accessibility/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/🔬️introspection/♿️vfs-feed-world-and-timeline-accessibility/🦀️.rs`
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/🔬️introspection/🏗️structure-dump-and-table-accessibility/🦀️.rs`
- `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END/wgpu-grid-keyboard-smoke.ts`

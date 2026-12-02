# Hub DIN 18599 registration crates

Problem: the hub workspace referenced `semio-hub-norm-energy-din18599-{editor,viewer}-registration`, which did not exist, so every hub cargo build failed at manifest load.

Created (under `🌎️hub/🧩️compositions/📕️norm/🧩️extensions/📒️energy/🗃️apps/⚡️din18599/`):
- `✏️editor/🪪️registration/🦀️.rs` + `📦️packages/🦀️rust/Cargo.toml`: `Din18599EditorCreate` (`AppCreate`, `App = Din18599EditorApp`) and `registration()`.
- `👁️viewer/🪪️registration/🦀️.rs` + `📦️packages/🦀️rust/Cargo.toml`: `Din18599ViewerCreate` and `registration()`.

Design: thin. `registration()` calls the already public `editor_registration::<Din18599PlayApp>(create_din18599_app())` / `viewer_registration::<Din18599Viewer>(create_din18599_viewer())`; `create` calls the public `editor_instance` / `viewer_instance` with the sibling crate's closed app enum. All come from `semio_plugin::plugin_app_close_prelude`. No framework change, so no new law.

Check results: see bottom.

## Check results (2026-11-30, private dir C:\t\reg, deleted afterwards)
- `cargo check --offline -p semio-hub-norm-energy`: PASS (first run needed two attempts: a peer's derive change broke `semio-plugin-decl-views`, fixed by that peer).
- `cargo check --offline -p semio-hub-fem-component --target wasm32-wasip2`: FAIL, unrelated to din18599: `error: queries overflow the depth limit!` while checking `semio-s-artifact-fem-3d`, then `could not compile` for `semio-hub-fem-2d-editor-app`, `semio-hub-fem-3d-editor-app`, `semio-hub-fem-3d-viewer-app`. No din18599 crate appears in the failing set. Likely needs `#![recursion_limit]` raise or a peer's in-flight derive expansion (empty-enum cold quote change); to be triaged by the FEM owner. The missing-manifest blocker is resolved.

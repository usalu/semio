# 🧾️ Changes in the live tree that no edit list carries (a1a6, written 27 Dec 03:45, before the file sync may overwrite them)

All paths below `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/` unless they start with `🧰️`.

1. `📦️packages/🦀️rust/Cargo.toml` (draw crate): dependency `semio-s-artifact-draw-drawing-editor-io-commands = { workspace = true }` (the manifest names it since `paged-imports`; without it the start's preflight refuses). Earlier also `semio-s-artifact-draw-drawing-geometry` (carried by `after-picture-fixes`).
2. `…/✏️editor/🎮️commands/📥️import-image/🧵️stream/🦀️.rs`, `fn ids`: the group recursion is `for child in (0..group.children.len()).filter_map(|at| group.children.get(at)) { ids(std::iter::once(child), held); }` (the old form instantiates itself without end: only a real build shows it).
3. `…/✏️editor/🧪️tests/🔬️archive-load/🦀️.rs` (list `load-with-live-operations-law` still has the wrong form): `canvas_pointer_move` is imported from `semio_s_artifact_draw_drawing_editor_tool`, not from `…_editor_commands`.
4. Same file (list `huge-fuel-load-law` / `-running-clock`): the one law is split into `a_drawing_opens_with_fuel_browser` (`1 << 40`), `…_two_to_the_32`, `…_harness` (`2_000_000`), all calling `opens_with_fuel(fuel)`.
5. Same file, `a_check_in_loads_in_rounds_proportional_to_its_edits` (on top of `check-in-law-admission`): a check-in only after an edit: `if edit == before && before > 0 { one commitCheckpoint }` (no second one), and `if after == 0 && before > 0`.
6. `…/✏️editor/🧪️tests/🔬️unit/✋️gesture-laws/🦀️.rs` (list `press-after-pencil-stroke-law` has one size): the law loops over 40, 120, 400, 1400 samples, prints `samples=` and `cubics=`, collects the slow ones and asserts at the end.
7. `🧰️framework/…/🔌️plugin/🧵️instance/👷️jobs/📥️staging/🔁️document-replacement/🦀️.rs:71` (list `load-ends-live-operations`): `Some(*id)!=issuer`, not `Some(**id)`.
8. `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/`: `hub_socket_reactor` moved to `🏠️workspace/🌐️socket-reactor/🦀️.rs` (new), mounted as `pub mod socket_reactor` (not wasm) in `🧱️foundation/🦀️.rs`; imported from there by `🗂️guest-document-codec/🦀️.rs` and `🛂️gateway-backend/🦀️.rs`; removed (with its `GatewayError` import) from `🤖️hub-agent-session/🦀️.rs`. Never compiled.
9. Lock files: draw `Cargo.lock` updated offline several times (new test crates, `picture-sweep-law` dev-dependency); no third-party version moved.

Applied by script, not as a JSON list: `german-spelling`, `test-targets`, a9ff's `split-editor-tests.py` and `rename-editor-tests.py`. Every JSON list applied by the tool is in `🧾️edits/applied.json`, with copies of the files before each step in `.cache/after-picture/<time>-<group>/`.

# DWG linked transient registry verification

The integrated registry case is running through `repo test-rust` with the exact path `semio_plugin_tests_19::window_transient_tests::retained_window_input_tests::render_target_captures_only_the_declared_attached_window`. The repository tool timed out after 300 seconds without a result while the machine capacity queue was oversubscribed. A new small DWG-native regression invokes the real registry for a foreign target, a wrong kind, an unregistered owner and an ordinary panel; its exact `repo test-rust` request likewise timed out after 300 seconds without a result.

The earlier native DWG ownership suites passed for AC1024 (three cases) and AC1018 (one case). An isolated Rust harness compiles the actual registry capture method against eight language-agnostic target fixtures; SQLite separately validates those addresses. The previous integrated registry attempts ended with exit 143 before the test executed. The isolated harness now also compiles and runs the new exact DWG regression body against the production capture method with structural registry and view stubs; both isolated Rust tests pass, as does the SQLite oracle. The integrated calls remain the evidence needed for actual type and lifecycle behavior. Capacity reported 16 active grants, 12 waiters, negative headroom and guard-mode pressure; no extra native compiler was launched into that pressure.

## Sources

- [Window transient registry](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window/🫧️transient/🦀️.rs)
- [Integrated registry test](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window/🫧️transient/🧪️tests/🪟️retained-window-input/🦀️.rs)
- [Render target cases](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window/🫧️transient/🧪️tests/🪟️retained-window-input/render-target.json)
- [DWG native registry regression](../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/🔟ac1024/🪆️subsets/✳️any/✏️editor/🎮️commands/🧪️tests/🦀️.rs)
- [Isolated production-method test](dwg-render-isolated.py)
- [SQLite independent oracle](dwg-scope-sqlite.py)
- [Earlier DWG report and full file inventory](dwg-current.md)

# Row-control ownership

The retained row lookup previously searched every window in lexical order. The native F2 path now captures the focused retained surface and its owning window, dispatch validates that the addressed window belongs to the captured app instance and the surface belongs to that window, and the retained lookup reads only that exact surface. Missing rows still use the existing localized refusal. Adjacent focus-window dispatch retains its separate owner-aware call.

Native behavioral tests added (not yet run):

- `row_controls_stay_with_their_window_when_row_keys_repeat` in `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧪️tests/🔬️wgpu-ui-command-wiring/📥️retained-input-commit-receipts/🦀️.rs`, with two retained documents carrying the same row key.
- `row_focus_refuses_a_surface_outside_the_issuing_owner` in `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🧪️tests/🔬️wgpu-shell-chrome-parity/🎯️focus-row-control/🦀️.rs`.

React has an analogous unresolved issue: its focus-row handler searches the global document for a row key, even though its keyboard dispatch captured a window.

Rust parser accepted all seven touched Rust sources. This is syntax verification only; native typechecking and test execution are outstanding.

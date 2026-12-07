# WGPU Tool Activation Audit

- WGPU tool-tab activation dispatches `setActiveTool`, but native shell dispatch intercepts only `setActiveUtility`; its host-effect handler drops `SetActiveTool`. Renderer source assigns the active tool only during tutorial restore and in tests. React writes its tool register for both action and effect.
- WGPU stores utilities by exact window ID and includes the map in each live view. A user utility action mutates that map before forwarding, but the plugin handles the action with an empty result and no effect. The native refresh scope is derived from that result and effects, so the changed host-owned utility itself earns no window-body refresh. React explicitly refreshes the changed window body.
- Existing WGPU shared-fixture coverage: `🐚️Shell/🧪️tests/🪟️wgpu-window-pane-chrome/🦀️.rs`, `guest_utility_assignments_preserve_armed_tools_and_window_scope`; dispatch owner coverage: `🐚️Shell/🧪️tests/🔬️wgpu-shell-input/⌨️retained-pane-focus-and-keyboard/🦀️.rs`, `retained_pane_actions_address_the_concrete_window_before_guest_admission`. The former currently seeds the app tool directly, so it does not prove tool activation.

Read-only inspection; no tests run.

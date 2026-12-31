# WGPU hosted dock solver test seam

The smallest existing source-level companion target is `semio-renderer-wgpu-dock-laws`, whose `Cargo.toml` lives under `🧱️elements/🛰️Dock/🧪️tests/🔬️laws/📦️packages/🦀️rust`. Its direct dock dependency is `semio-renderer-wgpu-dock` with `testkit`; it does not depend on `semio-renderer-wgpu-shell-dock` or the full shell. The latter shell-dock crate imports shell docs, plugins, surfaces, sync, windows, host and native service dependencies and is a higher tier.

Existing exact filter and normal command:

```sh
repo test-rust -- 'semio-renderer-wgpu-dock-laws::app_mode_layout_tests::every_painted_body_is_its_solved_frame'
```

The test in `🧱️elements/🛰️Dock/🧪️tests/🪟️app-mode-layouts/🦀️.rs:264–284` builds actual `DockState`s from the shared authored app fixture, applies mode layouts, obtains both `stack_frame_rects` and `stack_body_rects` using `Theme::default` and `FontAtlas::builtin`, and compares each painted body to its solved frame. Its sibling `every_window_instance_of_the_active_mode_is_laid_out_at_its_authored_fraction` checks IDs, kinds, focus, split fractions and rectangles. The main `semio-renderer-wgpu-dock` package's local test module is currently empty; the companion laws are the meaningful existing target.

The command was submitted and `repo test-rust` selected the one named companion library test. The Cargo lane reported that its case-sensitive compiler partition was unavailable and started prerequisite generated-source producers because source digests changed. The run was cancelled during generated-source preparation and did not reach the test; a low-memory runtime or passing result is therefore not established.

Public base-dock exports in `🛰️Dock/🎯️targets/🧊️wgpu/🦀️.rs:29–46` include `DockState`, `DockNode`, `DockStackTab`, `DockSide` and `dock_node_to_layout_root`. `DockStackTab::instance` preserves separate window ID and kind; `DockState::split_stack_with_instance` at `🎯️dock-state-render-and-drop/🦀️.rs:172–179` accepts both. `split_root_with_window` at lines 196–204 uses the ID as kind and is insufficient for a namespaced guest leaf whose ID differs from its declared kind.

A base-tier law can construct independent primary and hosted `DockState`s using the existing fixture, give overlapping authored kind IDs distinct concrete guest IDs, split the hosted root stack with `split_stack_with_instance`, and solve both against the same canvas. Assert the primary tree, active ID and frames remain unchanged, while hosted `window_instances` has both logical IDs and declared kinds, the hosted active ID is the new leaf, and both solved body frames tile the hosted bounds without gaps or overlaps. Reapply the hosted serialized layout and assert the two leaf IDs and kinds survive. This tests solver independence and geometry without a shell or GPU. It cannot prove the actual shell chooses the hosted tree, preserves owners and witnesses, renders retained bodies, or retires stale controls: those require a separate shell integration acceptance case as described in `wgpu-hosted-workspace-map.md`.

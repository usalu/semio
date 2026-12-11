# 🪢️ WGPU Lasso Implementation

Native selection recognizes `selectLasso` and `selectMarquee`; an armed selection utility takes precedence over the recorded method, matching the React contract. The retained gesture carries its method into drawing, polygon picking and both object and component action publication. A closed lasso remains a drag, and its release point is retained. Existing selection granularity and modifier merge remain in use.

Added Rust regression cases for a closed path and method/merge publication, and updated the existing polygon cursor fixture setup. `repo limits` reported zero over-limit units, with the interaction crate at 3973/4000 active lines. The shared language-neutral `🪢️lasso-polygon.json` now feeds a native cursor contract test; D3 polygonContains independently agrees with all three concave-path samples. An extracted native-method Rust harness requested a 128 MB admission but was cancelled after host recovery prevented admission; it did not compile or run. The native test and a real WGPU pointer journey remain unrun. A previously admitted broad build may have read the sources before these changes and cannot establish their correctness.

The ingress queue now resolves the armed utility before folding moves, retaining lasso samples even when the scene records rectangle. The Rust parse-only input paths are:

```text
🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🧵️interaction/⚙️authority-core/🦀️.rs
🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🧲️cursors/🔲️marquee/🦀️.rs
🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🧵️interaction/📜️plan-and-publish/🦀️.rs
🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🎛️host/🎬️render/🦀️.rs
🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🎛️host/🧪️tests/🔬️unit/🔲️cursor-and-marquee-laws/🦀️.rs
🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🧲️cursors/🧪️tests/🔬️unit/🦀️.rs
🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🎛️host/🧪️tests/🖱️pointer-gestures/🦀️.rs
🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🧵️interaction/🦀️.rs
🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🎛️host/🧪️tests/📇️surface-verbs/🦀️.rs
🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🎛️host/🧪️tests/📜️journal-sequences/🦀️.rs
🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🎛️host/🧪️tests/🔬️unit/🖼️reference-and-pick-lane-laws/🦀️.rs
🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🎛️host/🧪️tests/🔭️unit-2/🧲️native-gumball-and-primary-laws/🦀️.rs
🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧊️renderer/🛎️frame-actions/🎮️interaction-state/🖐️world-touch/🦀️.rs
🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧊️renderer/🛎️frame-actions/🎮️interaction-state/🦀️.rs
🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧊️renderer/🧾️frame-build/🧮️frame-transaction/🦀️.rs
🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧰️fixtures/🐚️shell/🦀️.rs
🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/⚙️EngineCanvas/🧪️tests/🧩️wgpu-engine-surfaces/🚪️engine-close-and-world3d-fixtures/🦀️.rs
🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🧪️tests/🎡️wgpu-wheel-and-escape-routing/🦀️.rs
```

Pinned nightly rustc 1.99.0 (9f36de775) accepted all 18 Rust paths with `-Zparse-crate-root-only --edition=2024`. This checks syntax only; native type checking and mounted runtime remain unverified.

## Even-Odd Parity and Utility Route

The shared fixture adds single- and double-traced loops while preserving its original path. Native candidate completion uses even-odd winding for points, segments and triangles; intersections and window/crossing direction are unchanged. The new native test covers both directions and both crossing modes but has not run. The extracted React `pointInPolygon` and D3 both passed 18 fixture comparisons, including both directions. Pinned nightly rustc 1.99.0 accepted the modified marquee source with `-Zparse-crate-root-only --edition=2024`; this is syntax validation only.

Source tracing finds a generic WGPU utility route: `paint_window_utilities_step` renders derived per-window nodes for an unfolded rail, `derive_window_utility_nodes` binds window IDs, `dispatch_action` toggles `setActiveUtility`, and `sync_engine_surface_states` copies it to the world session. This is not a mounted WGPU verdict: the appearance and activation of Sourcing’s Lasso Select in the actual rail, and end-to-end gesture and downstream propagation, remain unverified.

# Flow Drawing host test boundary

The host-test compilation unit was 4,907 active lines against the 4,000 limit. The bounded `repo limits --json '🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖍️drawing'` check now reports 3,979/4,000, no over-limit rows and one near warning. This leaves 21 lines of headroom on the current shared sources.

The production configuration was checked separately by inspecting the Drawing Rust cfg gates: all test-specific gates are positive `#[cfg(test)]`, and no `cfg(not(test))` source gates were present. Thus the production source unit is a subset of the passing host-test unit; the limits command did not emit an exact separate production count.

Cargo integration targets now cover drawing-kernel, scene-style, rectangle-wire, scene-read, geometry, and path-segment-json through existing public interfaces. Private-internal coverage remains in library unit tests: kernel boolean/serialization, geometry clips/boolean bounds, path conversion, and the text source ownership test. Scene-style fixture paths are decoded through the public DrawingNode serde interface. No production API was added. Existing fixtures and test cases were retained.

Changed files under `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖍️drawing`:

- `📦️packages/🦀️rust/Cargo.toml`, `🦀️.rs`, and `🔐️scene-read/🔣️wire/🦀️.rs` (test registration only).
- `🧪️tests/🔬️drawing-kernel/🦀️.rs`, `🧪️tests/🔬️drawing-kernel/🔒️unit.rs`, `🧪️tests/🔬️scene-style/🦀️.rs`.
- `🔐️scene-read/🔣️wire/🧪️tests/🦀️.rs`, `🔐️scene-read/🧪️tests/🦀️.rs`, `🔐️scene-read/🧪️tests/🌐️public.rs`.
- `🧪️tests/🔬️geometry/🦀️.rs`, `🧪️tests/🔬️geometry/🔒️unit.rs`, `🧪️tests/🔬️path-segment-json/🦀️.rs`, `🧪️tests/🔬️path-segment-json/🔒️unit.rs`.

The focused `repo test-rust --no-merge semio_os_flow_drawing::drawing_kernel::rect_exports_svg` route resolved correctly to the one integration target. Execution was cancelled while waiting for a 1,918 MB capacity reservation behind the ongoing native workload. No tests were executed; all six integration targets and the affected library tests still require targeted compilation and execution when capacity is available. The first attempt populated the shared locked registry before cancellation. No broad build or release was launched.

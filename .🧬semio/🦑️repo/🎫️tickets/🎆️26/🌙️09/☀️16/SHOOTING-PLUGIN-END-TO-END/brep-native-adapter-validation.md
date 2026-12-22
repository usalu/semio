# Native BRep adapter verification

The native package is semio-renderer-wgpu-icon-export under IconRenderHost/🎯️targets/🧊️wgpu/📤️export/📦️packages/🦀️rust. It depends on projected-linework, asset-authority, WGPU contracts and host, semio-os-infinite, scene and prepared UI, and other framework crates. Lib tests additionally enable job/testkit, prepared/testkit, thread-isolation/isolated and extra scene mesh/pass dependencies. Native p983de cached build units do not contain icon-export, infinite-world, or projected-linework; found caches for these are wasm32 and cannot link into a native test. The managed root check is separately queued.

The focused runner compiles the current projection crate and actual 📐️svg/🧊️brep-lines/🦀️.rs using cached host serde/serde_json and native nightly rustc. It supplies a matching Mat4 and exact transform function as stubs; it does not prove the full IconExport crate, mesh intake, frustum clipping or production renderer. The runner contains exact rustc argument construction and writes binaries under 🗑️generated.

Command: repo tools exec --light python -- ./.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️16/SHOOTING-PLUGIN-END-TO-END/brep-native-adapter-check.py

The first run found E0282 for the closure in brep-lines; annotating its input as [f64; 4] fixed it. The final run passed three tests: authored line, coordinate conversion and end-of-edge state; ellipse sampling and malformed source rejection; and handoff of the actual adapter output into the actual shared visibility kernel. The last case splits at screen x = -5 and +5 into visible/hidden/visible spans. The harness supplies the projection arithmetic and still does not test the full SVG pipeline. Native result: 3 passed, 0 failed.

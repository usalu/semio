# AC1024 native static screen

Read-only source screen while the official release is queued. The 38 AC1024 editor Rust files passed the existing tree-sitter parser (20261228T081129154Z-6220-a6f2as); all 35 literal include_str!/include_bytes! paths in that tree existed (20261228T081158535Z-7420-axbhqt). Syntax parsing is not Rust compilation or type checking.

A definite test-only dependency gap remains: ✏️editor/🧰️interaction-support/📦️packages/🦀️rust/Cargo.toml does not declare serde or serde_json, while its root mounts 📏️shapes/🦀️.rs, which under cfg(test) mounts 📏️shapes/🧪️tests/🦀️.rs; that test imports serde::Deserialize at line 2 and calls serde_json::from_str at line 17. The main editor crate dev-dependencies do not propagate to the separately tested support crate. This blocks support crate tests, not the ordinary non-test release build. No source was changed and no compilation run.

The shape fixture test now reads the same neutral JSON through existing semio-framework-pack-json and DslValue, retaining the orientation, endpoint and measurement assertions without serde dependencies or Cargo changes. Tree-sitter parsing passed in 20261228T081325800Z-10845-56kdvk; the independent Three.js oracle verified all six fixture cases in 20261228T081325771Z-10846-j8s9wa. This is not a Rust typecheck or execution of the Rust test. The test file claim remains held through capture.

# Native decoder retirement duplicate

Renderer run `20261217T073522340Z-27220-zuda3l` failed `semio-framework-value-native-decoding-retirement` with 195 errors including `super` above crate root. A previously removed duplicate manifest had reappeared and pointed at a Rust file designed as a private submodule of the canonical decoder, so it cannot compile as an independent crate.

Removed that duplicate manifest, the unused context-step dependency on it, its lock package record and the matching context-step lock edge. The canonical `semio-framework-value-native-decoding` still includes the module and declares the `native-continuation` integration test. A source scan found no surviving references to the retired crate. Independent `@iarna/toml` validation confirmed the remaining manifests and lock, including the separately fixed original-read edge. No heavy build was started.

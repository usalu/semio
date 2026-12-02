# Store Advisory Source Boundaries

A sequential live scan of 78 `semio-os-store*` manifests used `readRustSourceClosureV1` with baseline `wasm32-unknown-unknown` cfg and no features. The exact durable-group manifest at `🏪️store/🧩️composition/🗄️durable-group/📦️packages/🦀️rust/Cargo.toml` measured 277,787 bytes, 7 files and 2,730 active lines: 15,643 bytes above the generic 262,144-byte bound. The real prior admission stopped earlier at 269,550 bytes, so it only established a partial closure.

The `🏪️store/🎮️one-item/📬️publication/📦️packages/🦀️rust/Cargo.toml` closure measured 261,962 bytes, 18 files and 2,972 active lines, just 182 bytes below the generic byte bound. No other scanned Store package was over the generic limit or within 42,144 bytes of it; there were no scanner errors.

These are advisory live observations, not the actual Cargo graph, feature flags, compiler configuration or package-specific admission policy. Full rows are in generated `store-advisory.json`; executable input is `store-advisory-scan.ts`. No Cargo, graph or compiler process was started.

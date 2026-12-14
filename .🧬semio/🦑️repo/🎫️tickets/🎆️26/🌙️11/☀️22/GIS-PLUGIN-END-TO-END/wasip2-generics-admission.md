# WASIp2 Generics Configuration Admission

The fresh source cut `8c8ffa9db8a1` adds the authored rustc pair `-Z share-generics=yes` under `target.wasm32-wasip2.rustflags`; the previous signed cut `7acf563dff88` lacks it. The configuration documents the optimization as sharing monomorphizations to reduce Wasm code size. The admission policy rejected the pair before compilation.

The schema now declares that exact flag, value, receiver and configuration path. Admission accepts it only at the declared WASIp2 rustc path; other targets, rustdoc, environment declarations and alternate values remain refused. The neutral fixture with independent SQLite oracle reproduced the rejection before the change and passes afterward. Registered light Bun ran it and the existing hostile-selector suite: 3 tests, 139 assertions. Parsing each held cut's `.cargo/config.toml` through the actual admission function now succeeds for both; this does not replace a full Cargo configuration probe or signed startup.

Changed files: `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/⚙️configuration/🎟️admission/🧬️schema/🔣️.json`, `🟦️.ts`, and `🧪️tests/wasip2-generics.json` and `wasip2-generics.test.ts`. No build was started.

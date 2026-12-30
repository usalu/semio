# Native SIA bid VAT presence

The native bid importer reads VAT presence from the validated C203 condition. A price-only bid preserves the tender VAT and position overrides. An explicit C203 updates both, including when its value is zero. Retained invitations and bids can differ by an empty C000 header when neither contains VAT or neutral commercial conditions.

E1S and CRBX bid exports include C203 at zero. CRBX companion reconciliation checks the explicit-zero projection and uses the existing record and amount checks. Estimates and requests still omit C203 when their effective VAT is zero.

The Rust regression uses the same JSON fixture as the browser tests and uses the third-party ZIP reader to verify the CRBX member against the standalone E1S output. The pinned native SIA suite passed all 34 tests.

The final SIA package and its test targets passed locked Cargo checks for x86_64-pc-windows-msvc, x86_64-unknown-linux-gnu and wasm32-wasip2. The WebAssembly check used normal dependency retrieval after the first offline attempt found the pinned wasip2 dependency missing. These checks cover compilation only. See [the bid exchange checks](sia-tax-presence.md) for native execution with both optional cross-runtime suites enabled.

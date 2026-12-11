# MCP Preparation Single Flight

Native artifact preparation is scheduled across processes before the Warden build grant. One separately scheduled and admitted identity probe computes the Cargo closure and managed Rust compiler identity; an unknown identity fails closed to independent staging. Each caller rechecks the fingerprint after a shared build and separately admits the published executable and starts its own server. A changed input causes another flight; caller cancellation and leader loss use scheduler behavior. Plan, relay and staging output paths are omitted from the identity unless explicitly declared as runtime inputs.

Five lightweight tests passed with 41 assertions. The tests include real scheduler clients in separate processes, follower cancellation, leader cancellation and recovery, failed leader propagation, and neutral fixtures checked by SQLite and Ajv. Three production TypeScript files passed syntax parsing. The managed Rust toolchain identity probe succeeded. The full actual Cargo closure identity probe was canceled while waiting for the Warden grant, so its availability and cost on this checkout remain unverified. No full build or live MCP restart was done. Catalog preparation remains independent because its exact input identity was not established.

The dev-command patch is preserved in mcp-flight-dev.patch. The live files and their observed SHA-256 values at preparation are:

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🟦️.ts`: `0406c39b762471d509f9dd84403973bd7e31e0221a4b08398309deb312f68433`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/mcp-identity.ts`: `c126d07b020201837d9898f10db3e812d0ac37b4889e8766affb00076ed9c863`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📡️stdio/🎟️capacity/flight.ts`: `722667f6caafea75df0a5546ab3eaea754922fb69e4d43d3762b30ac9637750f`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📡️stdio/🎟️capacity/🧬️schema/🔣️.json`: `66983456030b35d1c5cc99b8943cfec39c8d607a4b88ca936ac216e0f05d6fcf`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📡️stdio/🎟️capacity/🧪️tests/flight.json`: `8ebe054867fe863496013692c22f316505c9027b83e3e192a803fe390dac23c3`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📡️stdio/🎟️capacity/🧪️tests/flight.test.ts`: `10a7984b56159d17ff4f111a3036332864a5f39dbed7d21924ef1985d606e923`
- `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/📡️stdio/🎟️capacity/🧪️tests/flight-worker.ts`: `7ca0a33702111b9c613aad09c3dd690efcf2cd08046b79694916e95629f337f6`

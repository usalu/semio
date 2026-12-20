# Fleet Verification Route

The read-only `repo fleet status --json --section=workers` reported four macOS workers ready (g1-m03, m07, m10, m13), but explicitly reported its workers section incomplete because the reader timed out. `repo fleet why-not-ready` timed out on the fleet store. These are not authoritative proof of current admission eligibility. Other returned rows include Linux m04 in backoff with directory partition capacity exceeded and Windows m05 offline.

The supported fleet cargo check operation checks one Cargo workspace including libraries, binaries and tests, with `repo fleet run cargo check --on=any`; its exposed MCP schema does not expose a package or target selector, so it cannot establish a focused exact-media-bridge or WASI check by itself. A focused package/target invocation and a usable platform-compatible worker have not been established; do not assume the whole-workspace fleet check is cheaper. For browser serve the current repo command catalogue instructs agents to use `repo serve start @semio-tech/framework-os-dev:dev-raster-react-prototype --wait-ready`. It can still trigger the large preparation closure and should not be launched while the existing run waits. No new builds were started.


## Exact component build in the promoted launcher

The promoted native launcher exposes `fleet run cargo build` beyond the connected MCP catalogue. It accepts a workspace, exact package, configuration, target, and local receipt directory. The operation used `🌎️hub`, `semio-hub-raster-component`, `prototype`, and `wasm32-wasip2`, with verified artifact output scoped to the ticket. Automatic dispatch first returned `no-cut` (run `20261220T052026398Z-41896-m4zaz5`) and then timed out reading fleet readiness and divergence (run `20261220T052053974Z-43086-yjydtw`). A named g1-m17 request initially returned `no-cut` (run `20261220T052128469Z-44499-getfsr`).

Independent observation verified the 23-origin cut was current and that both promoted native readers produced a complete cut response (run `20261220T052209409Z-46088-9154ku`). The live TypeScript and native cut readers also agreed on the 23-origin record (run `20261220T052221104Z-46555-bjqmih`). This confirms cut publication can be live between refused requests. A final named request also supplies the known platform, `darwin-arm64` (run `20261220T052232241Z-46870-p2ppex`).

The named platform request got past cut and worker placement. Its local process tree showed the enforcing launcher running `cargo metadata --no-deps --offline` for the Hub lock prerequisite (observation `20261220T052513944Z-52439-nevvb1`). The 512 MiB tool-query was still waiting at the time of the capacity observation. No worker compiler or returned WebAssembly artifact was observed.

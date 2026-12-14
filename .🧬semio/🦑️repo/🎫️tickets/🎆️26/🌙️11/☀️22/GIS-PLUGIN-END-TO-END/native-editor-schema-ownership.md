# Native Editor Schema Ownership

The observed Map create failed after guest read because the Map and Terrain editors both appeared to own `gis.map`. Terrain deliberately supports `s.gis.gismap` as its `map:in` input and lists the Map kind for that support; its own dialect is `s.gis.gisterrain` and its own document schema is `gis.terrain`. The installed-kind projection incorrectly treated every supported app artifact kind as an ownership claim.

The projection now includes each editor’s dialect and own I/O schema, and adds artifact-kind schema aliases and export formats only for declarations whose kind id equals that editor’s dialect kind. It retains all app media output ports. The strict resolver still rejects different editor owners of the same schema; validation fallback and bound export now use it rather than an arbitrary first match. Terrain’s descriptor, supported Map kind and `map:in` port remain untouched.

Neutral ownership vectors, the real GIS descriptor and independent Ajv/JavaScript oracles pass (run `20261213T163910081Z-62310-qrbn1m`, 3 tests, 18 assertions). The pre-fix boundary check was red in `20261213T163501780Z-50391-ushh4s`. Existing Rust owner vectors now cover same-plugin distinct-editor conflict and exact duplicate registration; a Rust descriptor/fixture test checks aliases, formats, Map/Terrain ownership and retained Map input. These Rust tests have not been compiled or run. Host-only Rust tests are gated for non-wasm, and both `include_str!` targets resolve to existing files.

The task-owned fresh native publication warm is `20261213T163722466Z-55949-gu5efa`; its second 2048 MB stage is waiting on managed capacity. The production source’s last edit was at 1797179922058 ms; the new receipt must be checked against that time before any smoke result is attributed to the fix. No signed capture was started for this change.

The warm entered Cargo on the retained `qf3ff80` lane, then was stopped gracefully with exit 130 at the coordinator’s request to free capacity for Terrain. No owner-fix native receipt or Rust test result has yet been obtained; the independent receipt observer remains separate.

The coordinated single retry is `20261213T165119546Z-85065-0hxxb8` using a fresh disposable folder. Its 320 MB service and first 2048 MB stage admitted; the nested 2048 MB stage is waiting on memory. The old unbound child is not an owner-fix verdict.


### Standalone prototype publication route

The warm launcher constructs `@semio-tech/framework-os-mcp-rs:build:prototype` and runs it via `repo run <target> --output=stream`, with `CARGO_INCREMENTAL=0` and its cargo owner PID. The project build target invokes its package script, whose `BuildScript` calls `buildMcpArtifactV1`; the shared binary contract states that any neutral-target build atomically publishes the executable and its `semio-os-mcp.sources.json` receipt. The registered standalone prototype selection therefore invokes the same artifact contract; reuse of individual Cargo units remains determined by matching unit keys and environment. No duplicate build was started.

The previous successful final qf3ff80 unit waited on 2951 MB then acquired an additional 698 MB, publishing key `c698d3f0` at peak RSS 4,499,357,696 bytes. The current final unit key `d7f455b3` requests 3561 MB initially. Current host reach varies with free memory; transient unreachable reports alone do not prove a permanent limit.


### Root publication routing audit

The root command registry declares `repo`, `dev`, `verify`, `test`, and `bench`; it does not declare a root `build os-mcp` route. The only production calls to `buildMcpArtifactV1` are the MCP package BuildScript, which requires an issued parent invocation and is normally dispatched by the registered project graph, and root `dev mcp stdio os`, which calls the same producer through a contained invocation while serving the warm gateway. No supported no-graph, no-standby root route was found. The native branch of the warm launcher calls the producer directly; the `repo run` staging fallback applies to other targets. No invocation was manufactured and no build started for this audit.

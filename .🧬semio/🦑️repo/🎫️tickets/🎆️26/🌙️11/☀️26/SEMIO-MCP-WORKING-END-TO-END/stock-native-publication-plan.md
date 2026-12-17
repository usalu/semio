# Stock Native MCP Publication Plan

The configured `.mcp.json` `semio` entry is `repo dev mcp stdio os` with the generated catalog, its `@semio-tech/s-dev-composition:generate` target, the repository folder, explicit scopes, and the checked-in host operation policy. Its normal launcher stages a native publication and catalog in prototype mode and admits the actual published executable through `withAdmittedPublishedCargoExecutableV1`; it does not need `SEMIO_OS_MCP_BIN`. Its warm gateway can answer handshake, ping and discovery before the native child is ready and can initially serve a previously admitted publication while staging. Consequently an SDK handshake or `tools/list` alone is not proof of the newly published server.

The independent managed native stage is the launcher's own authored selection:

```sh
repo run @semio-tech/framework-os-mcp-rs:build:prototype
```

Run it only after the already-active dependencies ensure is complete and under normal managed admission. The target's declared icon, schema and styling-token prerequisite owners run as needed; `buildMcpArtifactV1` builds the `semio-os-mcp` package/bin from its actual manifest, captures its source record and uses the managed published Cargo artifact owner. Do not copy a ticket-local executable into the publication. The launcher independently stages the configured generated-catalog target. After staging, verify its admitted source record and actual native-backed SDK requests rather than inferring success from a path.

Read-only inspection found a file at `.cache/b/r/m/published/6d3390d7b4aeb20c3436/prototype/semio-os-mcp` and its `semio-os-mcp.sources.json`. Its recorded build time is 2026-12-15 00:56:25 UTC; 432 of its 3332 existing source paths currently have a later filesystem modification time. This is an observation, not proof of content divergence or current admission. A new stage must issue and admit its own source identity; this retained binary alone is not evidence that the present working tree was published.

The generated catalog's actual `note` row selects `🌎️hub/🧩️compositions/🗒️note/🧩️component/📦️packages/🦀️rust`, whose Cargo package is `semio-hub-note-component`. The model builder derives the exact mode-specific child target from that catalog crate's package name:

```sh
repo run semio-hub-note-component:component:prototype
```

That target is the normal owner of the component generation, receipt, optional prepared actor and head. The older `semio-hub-note` composition crate is not the selected component package. At inspection the local products path `.cache/b/p/m/browser/prototype/component-models` was absent; this does not prove that another configured backing or a later publication is absent. The launcher resolves retained model generations through the products owner and checks the retained receipt and artifact contract; the on-demand missing-model path requests the package target. Model existence and internally valid receipt are not by themselves proof that its source matches the current tree. Do not fabricate a receipt or promote the ticket's staged models as stock.

After both owner publications are confirmed, invoke the actual `.mcp.json` command without `SEMIO_OS_MCP_BIN` or `SEMIO_MCP_COMPONENT_MODELS`, replacing only `--folder` with a fresh ticket-generated isolated workspace. A genuine SDK test should require a successful native-forwarded `context_resolve`, then create exact kind `s.note.note` and run open, validate and snapshot on the returned artifact; record the admitted executable source record and Note receipt/head identity as provenance. Do not treat warm prelude discovery as a completed native test. The requested executable stage exists, so no additional no-override admission harness was created in this slice. No build, launcher, native process, publication or global state change was performed.

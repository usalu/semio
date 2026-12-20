# GIS Domain Process Investigation

The existing `os-hub:gis-map-proposal-process-check` exercises two MCP clients against a real GIS Map artifact. It reads the initial canonical checkpoint, then verifies both clients refresh after an approved inference edit and after a durable undo. The process also checks ownership denial, stale undo denial and idempotent undo replay. The edit and undo requests themselves use the hub HTTP API; MCP supplies the checkpoint reads.

The gate builds the hub and MCP binaries under admitted resource controls after running native laws. A live, uncached invocation through `repo run` remained silent for more than four minutes during concurrent native builds. No process lifecycle pass or domain failure has been established. Repository blocker `g1-m14-178` records the lack of startup progress.

## Retained Note Probe

`note-domain-current.jsonl` tests a new Note, history, prepared grid visibility edit, invocation, and undo. Using the retained prototype MCP executable at `.cache/b/r/m/published/6d3390d7b4aeb20c3436/prototype/semio-os-mcp`, current catalog, and the retained Note model environment, the gateway advertised `note.document` and selected `s.note.note@1/*#editor`. Its create call returned `PLUGIN_UNAVAILABLE: retained MCP component was removed or replaced`; subsequent operations could not run. The retained model contains an actor image and descriptor but no `📦️component.wasm`, which the current resolver requires. Blocker `g1-m14-180` records the missing input. The older fixture kind `s.note.note@1/*#editor` itself was rejected as `INPUT_INVALID` by this catalog. This probe cannot establish current release behavior or a completed Note lifecycle.

The canonical build target is `semio-hub-note-component:component-model:prototype`. The MCP invocation timed out after 300 seconds before a compiler result (blocker `g1-m14-182`); a CLI invocation with `--exclude-dependencies --source=live` completed graph planning and is queued for a 4743 MB capacity reservation. Remote Cargo attempts did not start: Linux had no ready candidate, and `g1-m22` first timed out reading readiness and then refused because the local replica cut was missing or stale. No conclusion about current component compilation or publication follows from these admission failures.

A later single retry to `g1-m22` after a refreshed replica cut exited 2 with `scheduler status timed out for g1-m22`; no remote job was accepted. The local queue continued to wait for memory. Its CLI run ID is `20261220T014943851Z-29447-xredyy` and command session is `88209`.

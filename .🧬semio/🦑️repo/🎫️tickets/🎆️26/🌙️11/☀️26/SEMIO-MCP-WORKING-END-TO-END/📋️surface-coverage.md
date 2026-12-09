# 📋 Semio OS MCP Surface Coverage

Ticket: `SEMIO-MCP-WORKING-END-TO-END` (2026/11/26). Source of the surface: `🗑️generated/surface.json`, produced by `🐍️list-surface.py` (stdio start of the `semio` entry of `.mcp.json`, run from the repo root). Flow compared: `🧪️flow-e2e.jsonl` (41 lines).

## Server start

- Started with `repo dev mcp stdio os --catalog ... --folder .🧬semio/🔗space/os-mcp --scopes workspace.read,artifact.write,inference.execute,ui.observe,ui.control,conversation.write --operation-policy ...`.
- Start succeeded on the first poll. `tools/list` was non-empty at 16.9 s after launch, so no retries were needed (`toolsListAttempts` = 1). Exit code of the probe = 0.
- `serverInfo` = `{"name":"semio","version":"warming"}`. The server still reports `warming` at the time of the catalog read; the lists were complete anyway.
- Catalog counts: 28 tools, 49 resources (static and per-instance), 5 resource templates, 5 prompts. No `listErrors`. `stderrTail` was not needed because there was no error.
- Notifications observed during the probe are recorded in `surface.json` under `notifications`.

## Summary

| Kind | Declared | Exercised by flow | Not exercised |
|---|---|---|---|
| Tools | 28 | 25 | 3 (`inference_approve`, `ui_focus`, `ui_reveal`) |
| Resource templates | 5 | 0 | 5 |
| Static resources (declared, stable) | 7 | 1 (`semio://workspace`) | 6 |
| Per-artifact resource instances | 42 | 0 | 42 (session residue, see below) |
| Prompts | 5 | 0 | 5 |

Mismatch found: the flow reads `semio://artifact/${run}/history` (line 8). That URI is not in the catalog. The catalog only declares `semio://artifact/{artifactId}` and `semio://artifact/{artifactId}/inference/{field}`. Expect this call to fail with a non-`ok` outcome, or the flow is out of date with the surface. Verify before relying on line 8.

## Tools

Gates: `live shell` = needs an attached shell window (`ui.*`, `semio://window`, `semio://ui/*`). `approval` = destructive or human-approval gated. `none` = runs headless.

| # | Tool | Flow lines | Status | Gate | Headless expectation |
|---|---|---|---|---|---|
| 1 | action_cancel | 24 | covered | none | ok |
| 2 | action_invoke | 10, 13 | covered | none | ok |
| 3 | action_prepare | 9, 12, 16, 17, 20, 23 | covered | none | ok |
| 4 | artifact_create | 3, 28, 30 | covered | none | ok |
| 5 | artifact_export | 7, 29 | covered | none | ok |
| 6 | artifact_open | 4 | covered | none | ok |
| 7 | artifact_snapshot | 6 | covered | none | ok |
| 8 | artifact_validate | 5, 25 | covered | none | ok |
| 9 | capabilities_describe | 1 | covered | none | ok |
| 10 | capabilities_search | 11 | covered | none | ok |
| 11 | context_resolve | 2 | covered | none | ok |
| 12 | conversation_reply | 40 | covered | none | ok |
| 13 | history_redo | 15 | covered | none | ok |
| 14 | history_undo | 14 | covered | none | ok |
| 15 | inference_approve | none | **not covered** | approval (commits a proposal as an edit) | see row A1 |
| 16 | inference_cancel | 35, 37 | covered | none | ok, then PRECONDITION_FAILED on repeat |
| 17 | inference_events | 36 | covered | none | ok |
| 18 | inference_get | 33 | covered | none | ok |
| 19 | inference_list | 31 | covered | none | ok |
| 20 | inference_run | 32 | covered | none | ok |
| 21 | inference_submit | 34, 38 | covered | none | ok |
| 22 | job_cancel | 27, 39 | covered | none | PRECONDITION_FAILED on terminal job (line 27) |
| 23 | job_get | 26 | covered | none | ok |
| 24 | transaction_begin | 18, 21 | covered | none | ok |
| 25 | transaction_commit | 22 | covered | approval-like (commits saga) | ok |
| 26 | transaction_rollback | 19 | covered | none | ok |
| 27 | ui_focus | none | **not covered** | live shell | see row A2 |
| 28 | ui_reveal | none | **not covered** | live shell | see row A3 |

Covered tools that touch shell or approval: none of the 25 covered tools needs a live shell. `transaction_commit` commits a saga and is covered on the happy path.

### Proposed flow rows for uncovered tools

Expectations marked "proposed, unverified" are derived from the descriptions and schemas, not observed. Run them once to confirm.

```jsonl
{"name":"inference_approve","arguments":{"jobHandle":"missing-${run}","proposalHash":"0000000000000000000000000000000000000000000000000000000000000000"},"expect":"NOT_FOUND"}
{"name":"ui_focus","arguments":{"windowId":"missing-window-${run}"},"expect":"PLUGIN_UNAVAILABLE"}
{"name":"ui_reveal","arguments":{"anchor":"left","path":["artifacts"]},"expect":"PLUGIN_UNAVAILABLE"}
```

- A1 `inference_approve`: approval gated. A real approval needs a live proposal from `inference_submit` and its exact hash. The row above only exercises the refusal for an unknown job. `NOT_FOUND` is proposed, unverified (`NOT_FOUND` was observed once in existing run output).
- A2 `ui_focus`: live shell. Headless expectation `PLUGIN_UNAVAILABLE` is proposed, unverified, based on the description of `semio://window` (PLUGIN_UNAVAILABLE when no shell/folder is bound).
- A3 `ui_reveal`: live shell. Same proposal as A2. The `path` value `["artifacts"]` is an assumption about the panel path schema; the schema only states an array of strings.

## Resources

Flow coverage: only `semio://workspace` (line 41) is read. `semio://artifact/${run}/history` (line 8) is not in the catalog (see mismatch above).

| URI | Kind | Flow | Gate | Proposed flow row | Expect |
|---|---|---|---|---|---|
| `semio://workspace` | static | line 41 | none | (covered) | ok |
| `semio://capability` | static | not covered | none | `{"method":"resources/read","params":{"uri":"semio://capability"},"expect":"ok"}` | ok |
| `semio://workspace/artifacts` | static | not covered | none | `{"method":"resources/read","params":{"uri":"semio://workspace/artifacts"},"expect":"ok"}` | ok |
| `semio://window` | static | not covered | live shell | `{"method":"resources/read","params":{"uri":"semio://window"},"expect":"PLUGIN_UNAVAILABLE"}` | PLUGIN_UNAVAILABLE (proposed, unverified) |
| `semio://ui/active-context` | static | not covered | live shell | `{"method":"resources/read","params":{"uri":"semio://ui/active-context"},"expect":"PLUGIN_UNAVAILABLE"}` | PLUGIN_UNAVAILABLE (proposed, unverified) |
| `semio://ui/agent-messages` | static | not covered | live shell | `{"method":"resources/read","params":{"uri":"semio://ui/agent-messages"},"expect":"PLUGIN_UNAVAILABLE"}` | PLUGIN_UNAVAILABLE (proposed, unverified) |
| `semio://ui/selection` | static | not covered | live shell | `{"method":"resources/read","params":{"uri":"semio://ui/selection"},"expect":"PLUGIN_UNAVAILABLE"}` | PLUGIN_UNAVAILABLE (proposed, unverified) |
| `semio://capability/{id}` | template | not covered | none | `{"method":"resources/read","params":{"uri":"semio://capability/framework.createAlternative"},"expect":"ok"}` | ok |
| `semio://artifact/{artifactId}` | template | not covered | approval-free, untrusted content | `{"method":"resources/read","params":{"uri":"semio://artifact/e2e-note-${run}"},"expect":"ok"}` | ok (reads document bytes inside `untrusted`) |
| `semio://artifact/{artifactId}/inference/{field}` | template | not covered | none | `{"method":"resources/read","params":{"uri":"semio://artifact/e2e-gis-${run}/inference/s.gis.gismap.inference"},"expect":"ok"}` | ok (field name proposed, unverified) |
| `semio://window/{windowId}` | template | not covered | live shell | `{"method":"resources/read","params":{"uri":"semio://window/missing-window-${run}"},"expect":"PLUGIN_UNAVAILABLE"}` | PLUGIN_UNAVAILABLE (proposed, unverified) |
| `semio://job/{jobId}` | template | not covered | none | `{"method":"resources/read","params":{"uri":"semio://job/missing-${run}"},"expect":"NOT_FOUND"}` | NOT_FOUND (proposed, unverified) |

Per-artifact instances (not separate surface items): the catalog also lists 42 concrete URIs left by earlier runs (`semio://artifact/e2e-note-N`, `semio://artifact/e2e-note-N/inference`, `semio://artifact/stall-*`, `semio://artifact/sdk-*`, and others). These are instances of the two artifact templates above. They are not part of the declared surface and should not be treated as coverage targets.

## Prompts

None of the five prompts is covered by the flow (the flow never calls `prompts/get`). All take a `locale` argument (`en` or `de`).

| Prompt | Args | Gate | Proposed flow row | Expect |
|---|---|---|---|---|
| `explore_workspace` | locale | none | `{"method":"prompts/get","params":{"name":"explore_workspace","arguments":{"locale":"en"}},"expect":"ok"}` | ok |
| `inspect_artifact` | locale | none | `{"method":"prompts/get","params":{"name":"inspect_artifact","arguments":{"locale":"en"}},"expect":"ok"}` | ok |
| `safe_mutation` | locale | none | `{"method":"prompts/get","params":{"name":"safe_mutation","arguments":{"locale":"en"}},"expect":"ok"}` | ok |
| `undo_last_change` | locale | none | `{"method":"prompts/get","params":{"name":"undo_last_change","arguments":{"locale":"en"}},"expect":"ok"}` | ok |
| `drive_the_ui` | locale | live shell (text describes shell use; the prompt itself should render) | `{"method":"prompts/get","params":{"name":"drive_the_ui","arguments":{"locale":"en"}},"expect":"ok"}` | ok (proposed, unverified) |

Notes: `prompts/get` is not used by `probe-flow.py`'s existing flow; the rows above need `method` form, which the probe runner supports. No prompt needs human approval.

## Other observations

- Elicitation or human-approval tools in the catalog: none declared as elicitation. Approval-gated: `inference_approve`. Destructive: `transaction_commit`, `history_undo`, `history_redo` (they change the document).
- `inference_run` and `inference_submit` schemas require `retainedPolicy`, `workUnits`, `maximumElapsedMilliseconds` and `documentGeneration`/`revision`. The flow sets these; the proposed rows above do not invoke them.
- Raw evidence: `🗑️generated/surface.json`. Script: `🐍️list-surface.py`.

## Headless Run (2026-12-08 14:50, [🧪️flow-surface.jsonl](🧪️flow-surface.jsonl))

Without a shell, 22 of 22 calls behave as designed:

- **Resources and templates:** every one answers. That covers `semio://capability` (with `/{id}`), `semio://workspace` (with `/artifacts`), `semio://artifact/{id}` (with `/history`), and `semio://job/{id}`, which returns `NOT_FOUND` for an unknown job.
- **Prompts:** all 5 answer `ok`, in both en and de.
- **`inference_approve`:** an unknown job returns `NOT_FOUND`.
- **Shell surfaces:** `semio://window` (with `/{id}`), `semio://ui/*`, `ui_focus` and `ui_reveal` answer `PLUGIN_UNAVAILABLE` with a bilingual remedy ("start a Semio shell through `repo`"). That is the headless contract. A run with an attached shell is still open.

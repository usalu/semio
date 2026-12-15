# GIS live MCP probe 2026-12-14 00:55 CET

Native `semio-os-mcp stdio` (scopes workspace.read, artifact.write, inference.execute), catalog `cd330a22b48a…`.

| Step | Result |
|---|---|
| context_resolve | ok, headless, principal agent:local |
| capabilities_search gis | 76 GIS capabilities (Map + Terrain editor commands, import/compose, `gis.infer.s.gis.gismap.inference`) |
| inference_list | `s.gis.gismap.inference` v1 declared |
| artifact_create s.gis.gismap / s.gis.gisterrain | SUCCEEDED (31,499 / 3,138 bytes) |
| artifact_snapshot terrain | ok (pack 2,898 B, spr 240 B) |
| artifact_validate map and terrain | **BUDGET_EXCEEDED** "printing the `gis.map` document reached its codec budget before it settled" |
| action_invoke addFeature | **BUDGET_EXCEEDED** "document load did not settle its cancel within its wall budget (379 polls in 210 s, last status Running 118/120)" |
| artifact_export terrain | **INTERNAL** "document archive load made no progress for 30.45 s … archive unit stayed starved on items and its grant never funded the quoted phase", phase HydrateParent, hydration Fold 1/2, fold_job completed=1 output_ready=false |

Unrelated findings: `artifact_create s.stdio.json` → PRECONDITION_FAILED "schema s.stdio.json has multiple installed owners"; `s.procedural.generation3d` → PLUGIN_UNAVAILABLE (component model still preparing).

Blocker: guest document hydration (fold job) never produces output, so every load-based capability (validate, mutate, export) stalls.

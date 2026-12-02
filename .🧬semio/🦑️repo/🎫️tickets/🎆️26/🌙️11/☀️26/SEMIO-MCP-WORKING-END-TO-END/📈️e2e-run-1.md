# 📈️ First Full End-To-End Run (2026-12-01 08:30)

Flow: [🧪️flow-e2e.jsonl](🧪️flow-e2e.jsonl), driven by [🐍️probe-flow.py](🐍️probe-flow.py) against a fresh `repo dev mcp stdio os` launcher configured as in `.mcp.json`. 35 steps, 10 passed.

## Passing

| Step | Seconds |
| --- | --- |
| `capabilities_describe framework.createAlternative` | 9.2 |
| `context_resolve` | 0.05 |
| `artifact_create s.note.note` | **10.7** (budget 210; the old guest took 226.6) |
| `artifact_open` | 0.6 |
| `artifact_validate` | 14.3 |
| `artifact_snapshot` | 0.05 |
| `resources/read semio://artifact/…/history` | 0.01 |
| `capabilities_search` | 0.19 |
| `conversation_reply` | 0.07 |
| `resources/read semio://workspace` | 0.0 |

## Failing, by cause

| Cause | Steps | State |
| --- | --- | --- |
| Flow fixture passed `{"name":…}` to `framework.createAlternative`, whose input schema is `{}` | `action_prepare`, then every action, transaction, undo/redo and cancel step after it (13 steps) | Fixture fixed (`"input":{}`). Needs a rerun. |
| `artifact_export` and the later `artifact_validate` hit `BUDGET_EXCEEDED` after 213 s: "the document load did not settle its cancel within its wall budget" | 2 steps, plus `job_get` and `job_cancel` depending on them | Sonnet agent is investigating ([🔎️note-export-budget.md](🔎️note-export-budget.md)). |
| stdio component model not built | `artifact_export e2e-txt-1` (and the `artifact_create` before it) | stdio build 4 is running with the run-alone fix ([🔎️slice-run-alone.md](🔎️slice-run-alone.md)). |
| GIS component model missing (`model-missing`) | `artifact_create s.gis.gismap`, then every `inference_*` step after it (7 steps) | The GIS component build is queued after stdio. |

## Next

1. Build stdio, then GIS. Memory allows only one graph read at a time on this host.
2. Land the export and validate budget fix.
3. Rerun the full flow.

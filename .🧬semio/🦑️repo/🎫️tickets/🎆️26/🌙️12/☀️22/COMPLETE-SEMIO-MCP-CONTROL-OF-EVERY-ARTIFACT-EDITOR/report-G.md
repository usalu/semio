# 🧭 Report G: all-editors harness and component models (interim, paused by the coordinator)

## Status
- Not done: the harness has run on 1 of 100 kinds (`s.note.note`), with an earlier harness version and before the new tools were published. No component model was built by G.
- Model builds are paused on the coordinator's order.

## Files
- `all-editors.mjs` harness, resumable results in `🗑️generated/G/all-editors.json`. The current version is syntax-checked only, not run.
- `mcp-client.mjs` stdio client over the `.mcp.json` launch command.
- `build-models.mjs` model build with disk watch (stops under 8 GiB).

## Harness use
`node all-editors.mjs --rerun [plugin-or-kind …]`. Kinds of a plugin without a published model are recorded `blocked` without calling the server; `--allow-model-builds` calls anyway, which makes the launcher build the model.
Statuses: `pass`, `fail`, `n/a`, `blocked` (not run). One temporary folder workspace and one server per plugin, then a server restart for the restart steps. Presence and interaction are not compared across the restart (session-local).

## Note run (old harness, server without state/history/view tools)
| step | result | detail |
|---|---|---|
| create | pass | kind `s.note.note`; `s.note.note@1/*#editor` rejected with `INPUT_INVALID` (not in `installedKinds`) although the tool accepts app coordinates by its description |
| open | pass | `note.document`, 536 bytes |
| state | fail | `artifact_state: tool not published by the server` |
| action | pass | `addBlock {"kind":"text"}`, 71.5 s |
| historyGet | fail | `history_get: tool not published by the server` |
| undo, redo, commitCheckpoint, createAlternative, switchAlternative | fail | `history_apply: tool not published by the server` |
| viewGet | fail | `view_get: tool not published by the server` |
| viewSelection, viewInput | fail | `view_apply: tool not published by the server` |
| inferenceList | pass | 0 declared |
| inferenceGet | n/a | the kind declares no inference |
| validate | pass | |
| export | fail | `BUDGET_EXCEEDED: the document load reached its wall budget before it settled (956 polls in 150 s, last status Running 10695/10696)` |
| restartState, restartHistory | fail | tool not published; snapshot stamp unchanged after restart |

## Model builds
- Command: `node build-models.mjs` → `repo run-many --targets=component-model --projects=<47 packages> --configuration=prototype --parallel=1 --output=stream --language=en`.
- The launcher builds models with `<package>:component-model:prototype`, not `:component:prototype` as the roster says.
- A single `repo run …:component-model:prototype` spent about 25 minutes planning the project graph under memory contention and never reached compilation (blocker `g1-m14-387`).
- Disk: the published Note model generation is 148 MB and two generations are retained, so 47 new models need about 7 GB published (up to 14 GB with two generations each). Compile intermediates are unknown: no model build reached compilation. 21 GiB were free at the pause.
- The fleet tools offer no component build.

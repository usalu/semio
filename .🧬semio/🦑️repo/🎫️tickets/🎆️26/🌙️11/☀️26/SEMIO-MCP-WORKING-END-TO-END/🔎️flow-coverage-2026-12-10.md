# Flow coverage audit: semio MCP surface (2026-12-10)

Read-only audit of the 28 tools, 7 static and 5 templated resources, 5 prompts and the protocol list/subscribe methods, against the 19 `🧪️flow-*.jsonl` files in this ticket. Gates: `hub` = hub-bound flow, `shell` = needs a live shell, `gis` = needs the gis component model (missing today), `note` = note component. Headless ok = an ok row with no gate. Sections 1-6 are generated from the flows; 7-11 are findings.

## 1. Flow inventory

| File | Rows | No expect | Header lines |
|---|---|---|---|
| `e2e-fast` | 39 | 0 | 0 |
| `e2e` | 66 | 0 | 0 |
| `framework-capability` | 13 | 0 | 0 |
| `framework` | 17 | 0 | 0 |
| `gaps` | 25 | 0 | 0 |
| `gis-create-stall` | 1 | 0 | 0 |
| `hub-folder-refusal` | 4 | 0 | 1 |
| `hub` | 10 | 0 | 1 |
| `no-artifact` | 10 | 10 | 0 |
| `note-actions` | 26 | 0 | 0 |
| `note-create-build` | 1 | 0 | 0 |
| `note-create` | 1 | 0 | 0 |
| `note-export-stall` | 2 | 0 | 0 |
| `note-export` | 2 | 0 | 0 |
| `smoke` | 2 | 0 | 0 |
| `stdio-txt` | 4 | 0 | 0 |
| `surface` | 22 | 0 | 0 |
| `ui-shell` | 14 | 0 | 0 |
| `validate` | 4 | 0 | 0 |

## 2. Tools (28)

| Item | Rows (file:line→expect) | Headless ok | Gated ok | Status |
|---|---|---|---|---|
| `action_cancel` | e2e-fast:38→NOT_FOUND, e2e:24→ok, e2e:65→NOT_FOUND, gaps:24→NOT_FOUND, note-actions:23→ok | 2 | 0 | headless success |
| `action_invoke` | e2e:10→ok, e2e:13→ok, framework-capability:4→ok, framework-capability:7→ok, note-actions:9→ok, note-actions:12→ok | 6 | 0 | headless success |
| `action_prepare` | e2e:9→ok, e2e:12→ok, e2e:16→ok, e2e:17→ok, e2e:20→ok, e2e:23→ok, framework-capability:3→ok, framework-capability:6→ok, framework-capability:8→ok, framework-capability:9→ok, note-actions:8→ok, note-actions:11→ok, note-actions:15→ok, note-actions:16→ok, note-actions:19→ok, note-actions:22→ok | 16 | 0 | headless success |
| `artifact_create` | e2e-fast:2→ok, e2e-fast:3→ok, e2e-fast:4→ok, e2e-fast:16→ok, e2e:3→ok, e2e:28→ok, e2e:30→ok, e2e:42→ok, framework-capability:2→ok, gaps:1→ok, gis-create-stall:1→ok, hub-folder-refusal:3→ok, hub:3→ok, no-artifact:10→(none), note-actions:3→ok, note-create-build:1→ok, note-create:1→ok, note-export-stall:1→ok, note-export:1→ok, stdio-txt:1→ok, surface:2→ok, validate:2→ok | 16 | 5 | headless success |
| `artifact_export` | e2e:7→ok, e2e:29→ok, note-export-stall:2→ok, note-export:2→ok, stdio-txt:3→ok, stdio-txt:4→ok, validate:4→ok | 7 | 0 | headless success |
| `artifact_open` | e2e-fast:36→NOT_FOUND, e2e:4→ok, e2e:63→NOT_FOUND, framework:13→ok, gaps:22→NOT_FOUND, note-actions:4→ok, stdio-txt:2→ok | 4 | 0 | headless success |
| `artifact_snapshot` | e2e:6→ok, framework:14→ok, note-actions:6→ok | 3 | 0 | headless success |
| `artifact_validate` | e2e:5→ok, e2e:25→ok, note-actions:5→ok, note-actions:24→ok, validate:3→ok | 5 | 0 | headless success |
| `capabilities_describe` | e2e-fast:37→NOT_FOUND, e2e:1→ok, e2e:64→NOT_FOUND, framework-capability:1→ok, framework:12→ok, gaps:23→NOT_FOUND, note-actions:1→ok | 4 | 0 | headless success |
| `capabilities_search` | e2e:11→ok, framework-capability:5→ok, framework:11→ok, no-artifact:1→(none), note-actions:10→ok, smoke:2→ok, ui-shell:13→ok, ui-shell:14→ok | 7 | 0 | headless success |
| `context_resolve` | e2e-fast:1→ok, e2e:2→ok, framework:9→ok, framework:10→ok, hub-folder-refusal:2→ok, hub:2→ok, note-actions:2→ok, smoke:1→ok, surface:1→ok, validate:1→ok | 8 | 2 | headless success |
| `conversation_reply` | e2e-fast:14→ok, e2e-fast:29→ok, e2e-fast:30→INPUT_INVALID, e2e:40→ok, e2e:56→ok, e2e:57→INPUT_INVALID, framework:17→ok, gaps:15→PLUGIN_UNAVAILABLE, gaps:16→INPUT_INVALID, no-artifact:8→(none), note-actions:25→ok, ui-shell:9→ok, ui-shell:10→INPUT_INVALID | 7 | 0 | headless success |
| `history_redo` | e2e:15→ok, framework-capability:13→ok, note-actions:14→ok | 3 | 0 | headless success |
| `history_undo` | e2e-fast:39→NOT_FOUND, e2e:14→ok, e2e:66→NOT_FOUND, framework-capability:12→ok, gaps:25→NOT_FOUND, note-actions:13→ok | 3 | 0 | headless success |
| `inference_approve` | hub-folder-refusal:5→NOT_FOUND, hub:10→ok, hub:11→PRECONDITION_FAILED, surface:20→NOT_FOUND | 0 | 1 | success only gated (gis/hub) |
| `inference_cancel` | e2e-fast:9→ok, e2e-fast:11→PRECONDITION_FAILED, e2e:35→ok, e2e:37→PRECONDITION_FAILED, no-artifact:7→(none) | 0 | 2 | success only gated (gis) |
| `inference_events` | e2e-fast:10→ok, e2e:36→ok, hub:9→ok, no-artifact:6→(none) | 0 | 3 | success only gated (gis/hub) |
| `inference_get` | e2e-fast:7→ok, e2e:33→ok, hub:5→ok, no-artifact:4→(none) | 0 | 3 | success only gated (gis/hub) |
| `inference_list` | e2e-fast:5→ok, e2e:31→ok, framework:16→ok, hub:4→ok, no-artifact:2→(none) | 1 | 3 | headless success |
| `inference_run` | e2e-fast:6→ok, e2e:32→ok, hub:7→ok, no-artifact:3→(none) | 0 | 3 | success only gated (gis/hub) |
| `inference_submit` | e2e-fast:8→ok, e2e-fast:12→ok, e2e:34→ok, e2e:38→ok, hub-folder-refusal:4→NOT_FOUND, hub:8→ok, no-artifact:5→(none) | 0 | 5 | success only gated (gis/hub) |
| `job_cancel` | e2e-fast:13→ok, e2e-fast:35→NOT_FOUND, e2e:27→PRECONDITION_FAILED, e2e:39→ok, e2e:62→NOT_FOUND, gaps:21→NOT_FOUND | 0 | 2 | success only gated (gis) |
| `job_get` | e2e-fast:34→NOT_FOUND, e2e:26→ok, e2e:61→NOT_FOUND, gaps:20→NOT_FOUND | 1 | 0 | headless success |
| `transaction_begin` | e2e:18→ok, e2e:21→ok, framework-capability:10→ok, note-actions:17→ok, note-actions:20→ok | 5 | 0 | headless success |
| `transaction_commit` | e2e:22→ok, note-actions:21→ok | 2 | 0 | headless success |
| `transaction_rollback` | e2e:19→ok, framework-capability:11→ok, note-actions:18→ok | 3 | 0 | headless success |
| `ui_focus` | e2e-fast:31→INPUT_INVALID, e2e-fast:33→PLUGIN_UNAVAILABLE, e2e:58→INPUT_INVALID, e2e:60→PLUGIN_UNAVAILABLE, gaps:17→INPUT_INVALID, gaps:19→PLUGIN_UNAVAILABLE, surface:21→PLUGIN_UNAVAILABLE, ui-shell:1→ok, ui-shell:8→INPUT_INVALID | 0 | 1 | success only gated (shell) |
| `ui_reveal` | e2e-fast:32→INPUT_INVALID, e2e:59→INPUT_INVALID, gaps:18→INPUT_INVALID, surface:22→PLUGIN_UNAVAILABLE, ui-shell:6→ok, ui-shell:7→INPUT_INVALID | 0 | 1 | success only gated (shell) |

## 3. Resources, static (7) and templates (5)

| Item | Rows (file:line→expect) | Headless ok | Gated ok | Status |
|---|---|---|---|---|
| `semio://capability` | framework:6→ok, surface:3→ok | 2 | 0 | headless success |
| `semio://workspace` | e2e-fast:15→ok, e2e:41→ok, framework:5→ok, no-artifact:9→(none), note-actions:26→ok, surface:5→ok | 5 | 0 | headless success |
| `semio://workspace/artifacts` | surface:6→ok | 1 | 0 | headless success |
| `semio://window` | framework:7→PLUGIN_UNAVAILABLE, surface:10→PLUGIN_UNAVAILABLE, ui-shell:2→ok | 0 | 1 | success only gated (shell) |
| `semio://ui/active-context` | framework:8→PLUGIN_UNAVAILABLE, surface:12→PLUGIN_UNAVAILABLE, ui-shell:3→ok | 0 | 1 | success only gated (shell) |
| `semio://ui/agent-messages` | surface:13→PLUGIN_UNAVAILABLE, ui-shell:11→ok, ui-shell:12→ok | 0 | 2 | success only gated (shell) |
| `semio://ui/selection` | surface:14→PLUGIN_UNAVAILABLE, ui-shell:4→ok | 0 | 1 | success only gated (shell) |
| `semio://capability/{id}` | e2e-fast:22→NOT_FOUND, e2e:49→NOT_FOUND, gaps:8→NOT_FOUND, surface:4→ok | 1 | 0 | headless success |
| `semio://artifact/{artifactId}` | e2e-fast:20→NOT_FOUND, e2e:47→NOT_FOUND, gaps:6→NOT_FOUND, surface:7→ok | 1 | 0 | headless success |
| `semio://artifact/{artifactId}/inference/{field}` | e2e-fast:19→NOT_FOUND, e2e:46→NOT_FOUND, gaps:5→ok, hub:6→ok | 0 | 2 | success only gated (gis/hub) |
| `semio://window/{windowId}` | surface:11→PLUGIN_UNAVAILABLE, ui-shell:5→NOT_FOUND | 0 | 0 | **NO success row** |
| `semio://job/{jobId}` | surface:9→NOT_FOUND | 0 | 0 | **NO success row** |

## 4. Resources served but not in the declared catalog

| Item | Rows (file:line→expect) | Headless ok | Gated ok | Status |
|---|---|---|---|---|
| `semio://artifact/{id}/inference (per open artifact, listed)` | e2e-fast:18→ok, e2e:45→ok, gaps:4→ok | 3 | 0 | headless success |
| `semio://artifact/{id}/history (served, undeclared)` | e2e:8→ok, framework:15→ok, note-actions:7→ok, surface:8→ok | 4 | 0 | headless success |
| `semio://artifact/{id}/schema (served, undeclared)` | e2e-fast:17→ok, e2e-fast:21→NOT_FOUND, e2e:43→ok, e2e:48→NOT_FOUND, gaps:2→ok, gaps:7→NOT_FOUND | 3 | 0 | headless success |
| `semio://artifact/{id}/validation (served, undeclared)` | e2e:44→ok, gaps:3→ok | 2 | 0 | headless success |
| `semio://workspace/scopes/{space}/{doc}/descriptor (hub-bound)` | — | 0 | 0 | **NO success row** |
| `semio://workspace/scopes/{space}/{doc}/checkpoint (hub-bound)` | — | 0 | 0 | **NO success row** |

## 5. Prompts (5)

| Prompt | Rows (file:line→expect [locale]) | Headless ok | Status |
|---|---|---|---|
| `explore_workspace` | e2e-fast:23→ok [de], e2e:50→ok [de], framework:4→ok [(none)], gaps:9→ok [de], surface:15→ok [en] | 5 | headless success, locales ok: (none), de, en |
| `inspect_artifact` | e2e-fast:25→ok [en], e2e:52→ok [en], gaps:11→ok [en], surface:16→ok [de] | 4 | headless success, locales ok: de, en |
| `safe_mutation` | e2e-fast:24→ok [de], e2e-fast:28→ok [kl], e2e:51→ok [de], e2e:55→ok [kl], gaps:10→ok [de], gaps:14→ok [kl], surface:17→ok [en] | 7 | headless success, locales ok: de, en, kl |
| `undo_last_change` | e2e-fast:26→ok [de], e2e:53→ok [de], gaps:12→ok [de], surface:18→ok [en] | 4 | headless success, locales ok: de, en |
| `drive_the_ui` | e2e-fast:27→ok [de], e2e:54→ok [de], gaps:13→ok [de], surface:19→ok [en] | 4 | headless success, locales ok: de, en |

## 6. Protocol methods

| Item | Rows (file:line→expect) | Headless ok | Gated ok | Status |
|---|---|---|---|---|
| `tools/list` | framework:1→ok | 1 | 0 | headless success |
| `resources/list` | framework:2→ok | 1 | 0 | headless success |
| `resources/templates/list` | — | 0 | 0 | **NO success row** |
| `prompts/list` | framework:3→ok | 1 | 0 | headless success |
| `resources/subscribe` | — | 0 | 0 | **NO success row** |
| `resources/unsubscribe` | — | 0 | 0 | **NO success row** |

## 7. Uncovered surface items

No success row at all:
- Resource template `semio://window/{windowId}`: only a missing id is tested (`ui-shell:5` NOT_FOUND, `surface:11` PLUGIN_UNAVAILABLE). No existing-window read.
- Resource template `semio://job/{jobId}`: only NOT_FOUND (`surface:9`). No real job is read through the resource.
- `semio://workspace/scopes/{space}/{doc}/descriptor` and `/checkpoint` (hub-bound only): no row in any file.
- Protocol `resources/templates/list`, `resources/subscribe`, `resources/unsubscribe`: no row in any file. Only the TypeScript e2e test exercises subscribe.

Success only with a live shell attached (no stored output has passed these):
- Tools `ui_focus` (`ui-shell:1`) and `ui_reveal` (`ui-shell:6`).
- Resources `semio://window`, `semio://ui/active-context`, `semio://ui/selection`, `semio://ui/agent-messages` (`ui-shell:2-4, 11-12`).

Success only on the gis component (blocked today, see section 9):
- Tools `artifact_create` (gis kind), `inference_get`, `inference_run`, `inference_submit`, `inference_cancel`, `inference_events`, `job_cancel` (gis handle), and the gis part of `inference_list`.
- Resource `semio://artifact/{id}/inference/{field}`: only `hub:6` and `gaps:5` expect ok; `gaps:5` is contradicted by two other rows (8.2).

Success only in the hub-bound flow:
- Tool `inference_approve`: the only success row is `hub:10` (hub + gis). Headless it is covered only by the NOT_FOUND refusal (`surface:20`, `hub-folder-refusal:5`).

Rows exist, but no passing stored run covers them:
- The action, transaction and history chain (`action_prepare`, `action_invoke`, `action_cancel`, `transaction_*`, `history_*`, `artifact_export` on notes). The rows expect ok, but `e2e-out.jsonl` and `e2e-out-3.jsonl` return BUDGET_EXCEEDED or INTERNAL on `action_prepare`, and `e2e-out-4` and `e2e-fast-out` stop before this chain. Dependency: these run on `s.note.note` through `framework.createAlternative` or `framework.commitCheckpoint`.

## 8. Flow rows with suspicious expectations

Ranked by likelihood of a wrong expectation.

1. `flow-gaps.jsonl:15` `conversation_reply` (headless) expects PLUGIN_UNAVAILABLE. The handler answers ok with `shells: 0` whenever a bridge exists, and the default stdio launcher always has one. PLUGIN_UNAVAILABLE happens only with no bridge (`--no-bridge`; `🖥️ui/🦀️.rs` lines 136-138 and 169-175; README "conversation" and "Attaching a live shell from stdio"). Stored `e2e-out-3.jsonl` row 56 returned ok with `shells: 0`. The expectation should be ok, as in `e2e-fast:29`, `e2e:56`, `framework:17`, `note-actions:25`. The existing `mcp-coverage-matrix.md` (section 3, row 26) and `surface-coverage.md` say conversation_reply needs a shell. That is wrong: headless success is covered by 7 rows.
2. `flow-gaps.jsonl:5` `semio://artifact/gap-note/inference/s.gis.gismap.inference` expects ok. `e2e:46` and `e2e-fast:19` expect NOT_FOUND for the same artifact and field, and the stored output returns NOT_FOUND ("no inference service `s.gis.gismap.inference` is declared", -32602). The gaps row is wrong.
3. `resources/read semio://artifact/{missing}/schema` expects NOT_FOUND (`e2e:48`, `e2e-fast:21`, `gaps:7`). Stored output returns PLUGIN_UNAVAILABLE ("has no schema", -32603; `e2e-fast-out.jsonl` row 21, `e2e-out-3.jsonl` row 48). Either the handler should answer NOT_FOUND for an unknown artifact, or the three rows should expect PLUGIN_UNAVAILABLE. Decide in source, then align all three. The README documents PLUGIN_UNAVAILABLE for this case only on hub-origin workspaces.
4. `semio://artifact/{id}/history|schema|validation|inference` expect ok in 13 rows. The README documents them as readable sub-resources, so the expectation matches the README. They are not in the declared catalog (`🧠️context/🦀️.rs` lines 127-141), and no test compares catalog to served. A catalog gap, not a flow bug.
5. `flow-note-actions.jsonl:7` reads `semio://artifact/e2e-note-2/history`. That artifact is created only in `flow-note-create.jsonl`. Run alone, the expectation fails.
6. Fixed artifact ids (no `${run}`): `flow-note-actions:3` (e2e-note-13), `flow-framework-capability:2` (flow-note-1), `flow-note-create:1` (e2e-note-2), `flow-note-create-build:1` (gp-note-1), `flow-note-export:1` (exp-note-1), `flow-stdio-txt:1` (e2e-txt-x), `flow-no-artifact:10` (e2e-txt-2). A second run hits a duplicate, so artifact_create expecting ok gets PRECONDITION_FAILED (seen in `e2e-out.jsonl` row 3). The TypeScript e2e test (`🧪️tests/🔄️end-to-end/🟦️.ts` line 153) asserts duplicate refusal as correct. `flow-framework:13` (`artifact_open e2e-note-1`) also depends on another file.
7. Race-prone pairs. `e2e-fast:9` and `e2e:35` (inference_cancel expects ok right after submit) return PRECONDITION_FAILED if the job already finished. `e2e-fast:13` and `e2e:39` (job_cancel on sub2 expects ok) have the same race. `e2e:27` (job_cancel on the validate job expects PRECONDITION_FAILED) assumes that job is already terminal, and returns ok otherwise. The gis pairs are blocked anyway.
8. `flow-no-artifact.jsonl`: all 10 rows have no `expect`, so the file asserts nothing. Rows 2-7 use `e2e-probe-1`, which the file never creates.
9. `flow-framework.jsonl:4` calls `prompts/get explore_workspace` without a locale and expects ok. The code treats a missing locale as English (`💬️prompts/🦀️.rs` line 18). CLAUDE.md forbids a default language, and the descriptor says "en (default)". The row matches the code, but the design conflicts with the project rule. Decide; not a flow bug.
10. `e2e-out-3.jsonl` records expectations that differ from the current `flow-e2e.jsonl` at rows 40, 46 and 56, so it ran an older flow and is not evidence for the current file.
11. `flow-hub.jsonl` and `flow-hub-folder-refusal.jsonl` start with a `#` line, which is not JSON. The runner must skip it. Both need the HUB_* environment.
12. `flow-ui-shell.jsonl` expects ok on every shell row. Without a shell it cannot pass. Its header should say it is shell-only.

## 9. Gis, note, shell and hub dependencies

- Gis: rows with `gis` in their JSON, or a handle produced by a gis row, are gated. Stored runs show PLUGIN_UNAVAILABLE with `cause: "model-missing"` and `missingModel.pluginId: "gis"` (`e2e-fast-out.jsonl` row 4). No gis success has been observed. Rows: `e2e-fast:4-8, 12`, `e2e:30-38`, `no-artifact`, `gis-create-stall`, and the hub files.
- Note: the `s.note.note` rows (create, validate, export, snapshot, capability describe, action prepare and invoke, history, transaction) are the only headless success path for the action chain. Note create and read succeed in stored runs (`surface-out-2.jsonl`, `e2e-fast-out.jsonl`). Note action rows were BUDGET_EXCEEDED in the stored runs that reached them.
- Shell: `ui_focus`, `ui_reveal`, `semio://window*`, `semio://ui/*`. `conversation_reply` is not shell-gated (shells: 0 is ok).
- Hub: `flow-hub*.jsonl`.

## 10. Stored output evidence

| File | Time | Result |
|---|---|---|
| `surface-out-2.jsonl` | 2026-12-08 16:42 | 22/22 PASS, headless |
| `e2e-out.jsonl` | 2026-12-08 13:34 | 10/41 pass. BUDGET_EXCEEDED on action_prepare and artifact_export, gis PLUGIN_UNAVAILABLE |
| `e2e-out-3.jsonl` | older, 66 calls | 31 pass, FAIL. Expectations differ from current file (8.10) |
| `e2e-out-4.jsonl` | 2026-12-09 01:53 | 28/39 pass, FAIL. gis model-missing; row 21 wrong expectation (8.3) |
| `e2e-fast-out.jsonl` | 2026-12-09 02:28 | 28/39 pass, FAIL. Same causes as e2e-out-4 |

No stored output exists for `flow-ui-shell.jsonl`, `flow-validate.jsonl`, `flow-hub*.jsonl`, `flow-gaps.jsonl`, `flow-note-actions.jsonl` or `flow-framework*.jsonl`.

## 11. Method and limits

- Read-only. No flow was run and no tool was called. Expectations were checked against handler source, the README and the stored outputs in `🗑️generated/`.
- Tables come from the 19 flow files as they were at audit time. `flow-ui-shell.jsonl` and `flow-validate.jsonl` appeared during the audit and are included.
- Gate tags come from file name, tool or resource name, and `gis`/`note`/hub markers in the row JSON, propagated through `${handle.}` references. Rows with no `expect` count as no assertion.

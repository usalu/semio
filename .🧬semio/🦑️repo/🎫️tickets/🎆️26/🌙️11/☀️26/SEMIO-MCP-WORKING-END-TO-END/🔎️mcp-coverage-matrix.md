# MCP Coverage Matrix: semio OS gateway

Ticket: `SEMIO-MCP-WORKING-END-TO-END` (2026/11/26). Read-only audit, no source edited.

Inputs:
- Source: `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/` (root `🦀️.rs`, `🧠️context/`, `🖥️ui/`, `🗿️artifact/`, `💡️inference/`, `💬️prompts/`, `🏠️workspace/`, `🔀️dispatch/`, `⚠️errors/`).
- Flows: `🧪️flow-smoke.jsonl` (2 rows), `🧪️flow-surface.jsonl` (22 rows), `🧪️flow-e2e.jsonl` (41 rows). Other flows in the folder (`flow-framework*.jsonl`, `flow-no-artifact.jsonl`, `flow-note-*.jsonl`, `flow-stdio-txt.jsonl`) are listed in the "Other flows" column for completeness.
- Stored run outputs: `🗑️generated/surface-out-2.jsonl` (16:42, 22/22 PASS, matches the current `flow-surface.jsonl` row for row) and `🗑️generated/e2e-out.jsonl` (13:34, 10 passed, 16 failed, 15 skipped, verdict FAIL). Earlier `surface-out.jsonl` (14:51) is FAIL 15/22 against an older flow version.

Column legend:
- U = `flow-surface.jsonl` row number. E = `flow-e2e.jsonl` row number. S = `flow-smoke.jsonl` row number.
- "Stored" = outcome recorded in the stored run files above.
- "Shell" = needs an attached shell UI (a shell dialed into `/bridge`). Without one, the gateway answers `PLUGIN_UNAVAILABLE`.

## 1. Corrections to `📋️surface-coverage.md`

The existing report reads only `flow-e2e.jsonl` and contradicts itself in places. Verified corrections:

1. Stale "not covered" claims. `inference_approve`, `ui_focus` and `ui_reveal` (U20-U22) and all five prompts (U15-U19) are in `flow-surface.jsonl`. The stored `surface-out-2.jsonl` passes all 22 rows. The report's tool and prompt tables are wrong on this point.
2. `conversation_reply` needs a shell. The report's gate is "none". `resolve_bridge` returns a shell only after one dials in (`🖥️ui/🪢️shell-command-dispatch/🦀️.rs:22`). Without one the handler returns `PLUGIN_UNAVAILABLE` (`🖥️ui/🦀️.rs`, `conversation_reply_handler`). The flow rows that expect `ok` for it (`flow-e2e` row 40, `flow-framework` row 17, `flow-note-actions` row 25) only pass with a shell attached. Stored e2e row 40 is `ok`, so that run had a shell.
3. `semio://artifact/{id}/history` is not declared, but it is served. The artifact module reads it internally (`🗿️artifact/🦀️.rs:86-89`), and `surface-out-2.jsonl` row 8 returns `ok`. The report's "expect a non-ok outcome" warning is wrong. The real gap is declared versus served: `/history`, `/schema`, `/validation`, and `/inference` (no field) are served but absent from the catalog.
4. The stored e2e run is not green and the report does not say so. `e2e-out.jsonl`: 10 passed, 16 failed, 15 skipped. Details in section 2.
5. Surface counts verified against source: 28 tools (`GATEWAY_TOOL_NAMES` in `🦀️.rs`, lines 62-90), 7 static resources, 5 resource templates, 5 prompts (`💬️prompts/🦀️.rs`, `GATEWAY_PROMPT_NAMES`). Per-artifact resource instances (49 total in the catalog snapshot) were not re-verified.

## 2. Stored e2e run (`e2e-out.jsonl`, 13:34)

Passing: rows 1, 2, 4, 5, 6, 8, 11, 28, 40, 41.

Failing (16):
- `PRECONDITION_FAILED`: row 3 (artifact_create), row 25 (artifact_validate).
- `BUDGET_EXCEEDED`: rows 7, 9, 16, 17, 20, 23, 29 (artifact_export and action_prepare).
- `INTERNAL`: row 12 (action_prepare).
- `PLUGIN_UNAVAILABLE`: rows 30, 31, 33, 34, 38. Row 30 (`artifact_create` kind `s.gis.gismap`) ran for 830 s before failing.
- `NOT_FOUND`: row 32 (inference_run).

Skipped (15): rows 10, 13, 14, 15, 18, 19, 21, 22, 24, 26, 27, 35, 36, 37, 39. The skips are unresolved `${...}` references. Every handle comes from an `action_prepare` that failed with `BUDGET_EXCEEDED`, so the whole action, transaction, history, job and inference-cancel chain was never exercised in this stored run.

Two things hold regardless of the stored run:
- Inference rows 30-39 need a gis service plugin and a hub binding (`--hub <url> --space <id>`, per `hub_inference_binding_required`, `💡️inference/💼️jobs/📡️hub-wire/🦀️.rs:604`). The flow sets neither, and the report does not mention it. `PLUGIN_UNAVAILABLE` is consistent with either missing; this audit did not separate them.
- The stored e2e run predates the stored surface run by three hours. Re-run both before trusting either as current.

## 3. Tools (28)

| # | Tool | U | E | S | Other flows | Stored result | Shell | Other precondition |
|---|---|---|---|---|---|---|---|---|
| 1 | capabilities_search | - | 11 | 2 | framework-capability, framework, no-artifact, note-actions | e2e 11 ok | no | none |
| 2 | capabilities_describe | - | 1 | - | framework-capability, framework, note-actions | e2e 1 ok | no | none |
| 3 | context_resolve | 1 | 2 | 1 | framework (x2), note-actions | U1 ok, e2e 2 ok | no | none |
| 4 | action_prepare | - | 9, 12, 16, 17, 20, 23 | - | framework-capability (x4), note-actions (x6) | 0 of 6 ok (BUDGET_EXCEEDED x5, INTERNAL x1) | no | budget, see section 2 |
| 5 | action_invoke | - | 10, 13 | - | framework-capability (x2), note-actions (x2) | skipped | no | depends on row 4 |
| 6 | action_cancel | - | 24 | - | note-actions | skipped | no | depends on row 4 |
| 7 | transaction_begin | - | 18, 21 | - | framework-capability, note-actions (x2) | skipped | no | depends on row 4 |
| 8 | transaction_commit | - | 22 | - | note-actions | skipped | no | depends on row 21 |
| 9 | transaction_rollback | - | 19 | - | framework-capability, note-actions | skipped | no | depends on row 18 |
| 10 | history_undo | - | 14 | - | framework-capability, note-actions | skipped | no | depends on row 13 |
| 11 | history_redo | - | 15 | - | framework-capability, note-actions | skipped | no | depends on row 14 |
| 12 | artifact_open | - | 4 | - | framework, note-actions, stdio-txt | e2e 4 ok | no | none |
| 13 | artifact_create | 2 | 3, 28, 30 | - | many (note-*, framework, stdio-txt) | U2 ok; E3 PRECONDITION_FAILED; E28 ok; E30 PLUGIN_UNAVAILABLE | no | E30 needs gis plugin |
| 14 | artifact_validate | - | 5, 25 | - | note-actions (x2) | E5 ok; E25 PRECONDITION_FAILED | no | none |
| 15 | artifact_snapshot | - | 6 | - | framework, note-actions | e2e 6 ok | no | none |
| 16 | artifact_export | - | 7, 29 | - | note-export, note-export-stall, stdio-txt (x2) | BUDGET_EXCEEDED x2 | no | budget |
| 17 | inference_list | - | 31 | - | framework, no-artifact | PLUGIN_UNAVAILABLE | no | hub and gis plugin |
| 18 | inference_get | - | 33 | - | no-artifact | PLUGIN_UNAVAILABLE | no | hub and gis plugin |
| 19 | inference_run | - | 32 | - | no-artifact | NOT_FOUND | no | needs row 30 artifact |
| 20 | inference_submit | - | 34, 38 | - | no-artifact | PLUGIN_UNAVAILABLE x2 | no | hub or guest site |
| 21 | inference_events | - | 36 | - | no-artifact | skipped | no | depends on row 34 |
| 22 | inference_cancel | - | 35, 37 | - | no-artifact | skipped | no | depends on row 34 |
| 23 | inference_approve | 20 | - | - | none | U20 NOT_FOUND (pass) | no | real approval needs a proposal and its hash: not covered |
| 24 | ui_focus | 21 | - | - | none | U21 PLUGIN_UNAVAILABLE (pass) | yes | none |
| 25 | ui_reveal | 22 | - | - | none | U22 PLUGIN_UNAVAILABLE (pass) | yes | none |
| 26 | conversation_reply | - | 40 | - | framework (row 17), no-artifact, note-actions (row 25) | E40 ok (shell was attached) | yes | headless it returns PLUGIN_UNAVAILABLE |
| 27 | job_get | - | 26 | - | none | skipped | no | depends on row 22 |
| 28 | job_cancel | - | 27, 39 | - | none | skipped | no | depends on rows 26, 37 |

Uncovered tools: none is absent from every flow. `inference_approve` has only a refusal row (NOT_FOUND). Its happy path is uncovered. `ui_focus` and `ui_reveal` have only their headless refusal row. Their happy paths are uncovered and need a shell.

## 4. Resources

Static (7 declared):

| URI | U | E | Other flows | Stored result | Shell | Note |
|---|---|---|---|---|---|---|
| semio://capability | 3 | - | framework (row 6) | U3 ok | no | |
| semio://workspace | 5 | 41 | framework (row 5), note-actions | U5 ok; E41 ok | no | |
| semio://workspace/artifacts | 6 | - | none | U6 ok | no | |
| semio://window | 10 | - | framework (row 7) | U10 PLUGIN_UNAVAILABLE | yes | |
| semio://ui/active-context | 12 | - | framework (row 8) | U12 PLUGIN_UNAVAILABLE | yes | |
| semio://ui/agent-messages | 13 | - | none | U13 PLUGIN_UNAVAILABLE | yes | read-once inbox |
| semio://ui/selection | 14 | - | none | U14 PLUGIN_UNAVAILABLE | yes | |

Resource templates (5 declared):

| Template | U | E | Other flows | Stored result | Shell | Note |
|---|---|---|---|---|---|---|
| semio://capability/{id} | 4 | - | none | U4 ok | no | `framework.createAlternative` |
| semio://artifact/{artifactId} | 7 | - | none | U7 ok | no | |
| semio://artifact/{artifactId}/inference/{field} | - | - | none | not run | no | UNCOVERED |
| semio://window/{windowId} | 11 | - | none | U11 PLUGIN_UNAVAILABLE | yes | |
| semio://job/{jobId} | 9 | - | none | U9 NOT_FOUND | no | `missing-${run}` |

Served but undeclared (absent from the catalog, answered by the gateway):

| URI | U | E | Other flows | Stored result | Shell | Note |
|---|---|---|---|---|---|---|
| semio://artifact/{id}/history | 8 | 8 | framework (row 15), note-actions (row 7) | U8 ok; E8 ok | no | served by `🗿️artifact`, not declared |
| semio://artifact/{id}/schema | - | - | none | not run | no | served (`🏠️workspace` test `folder-reopen`), undeclared |
| semio://artifact/{id}/validation | - | - | none | not run | no | served (`🏠️workspace` tests), undeclared |
| semio://artifact/{id}/inference | - | - | none | not run | no | served without field (`💡️inference/🛠️tools-and-resources`), undeclared |
| semio://workspace/scopes/{space}/{doc}/descriptor and /checkpoint | - | - | none | not run | no | hub-bound only; needs `--hub --space` |

Per-artifact resource instances from earlier runs are residue, not surface, and are not counted.

## 5. Prompts (5)

| Prompt | Locales run | U | E | Other flows | Stored result | Shell |
|---|---|---|---|---|---|---|
| explore_workspace | en | 15 | - | framework (row 4, en) | U15 ok | no |
| inspect_artifact | de | 16 | - | none | U16 ok | no |
| safe_mutation | en | 17 | - | none | U17 ok | no |
| undo_last_change | en | 18 | - | none | U18 ok | no |
| drive_the_ui | en | 19 | - | none | U19 ok | no (text refers to a shell; the prompt renders headless) |

Gaps: `de` is run only for `inspect_artifact`. Unknown-locale fallback to English is source-verified (`💬️prompts/🧪️tests/🔬️quick/🦀️.rs:34-37`) but not flow-covered.

## 6. Protocol methods outside the 28/7/5/5 surface

- tools/list, resources/list, prompts/list: `flow-framework.jsonl` rows 1-3. Not in the three named flows.
- resources/subscribe, resources/unsubscribe: not in any flow file. Only the TypeScript e2e test (`🧪️tests/🔄️end-to-end/🟦️.ts`) exercises them.

## 7. Uncovered items

Uncovered by every flow file in the ticket:
1. `semio://artifact/{artifactId}/inference/{field}` (declared template).
2. Served but undeclared: `/schema`, `/validation`, `/inference` (no field).
3. `inference_approve` happy path (needs a proposal and its hash).
4. Destructive-action approval path (`approval_required`, `approval_denied`). No flow file triggers it.
5. Headless negative cases for most tools (`NOT_FOUND`, `INPUT_INVALID`). Only `job/{id}`, `inference_approve` and `ui_*` have one.
6. `conversation_reply` headless refusal, and `ui_focus` / `ui_reveal` input validation (all source-verified).
7. Prompt locales: `de` for four of five prompts, unknown-locale fallback.
8. `resources/subscribe` and `resources/unsubscribe`.
9. Happy path of the action, transaction, history and job chain (covered by rows, but red in the stored run, so unproven).
10. Live-shell happy paths: `ui_focus`, `ui_reveal`, `semio://window*`, `semio://ui/*`.
11. Hub-only surfaces: `semio://workspace/scopes/*`, inference with a hub binding.

## 8. Proposed rows

Written to `🧪️flow-gaps.jsonl` in this ticket folder: 25 headless rows, self-contained, same format as the existing rows. The basis column says whether each expectation was checked against source or follows the error-code convention. A convention-based expectation that does not match is a finding, not a bug in the flow.

| Lines | Rows | Basis for expectation |
|---|---|---|
| 1-5 | artifact_create note, read schema, validation, inference (no field), inference/{field} | Schema and validation: served by workspace (tests). Inference: `read_inference_resource`; unverified, confirm on run. |
| 6-8 | missing-artifact read, missing schema read, unknown capability read: NOT_FOUND | Convention; the folder-workspace test asserts an error. Confirm code. |
| 9-13 | prompts/get explore_workspace de, safe_mutation de, inspect_artifact en, undo_last_change de, drive_the_ui de | Prompts exist in all locales (`💬️prompts/🦀️.rs`). Expect ok. |
| 14 | safe_mutation with locale kl: ok | Source-verified (English fallback test). |
| 15 | conversation_reply headless: PLUGIN_UNAVAILABLE | Source-verified (`bridge_not_running_error`). |
| 16 | conversation_reply with empty text: INPUT_INVALID | Source-verified (input check precedes bridge check). |
| 17 | ui_focus with numeric windowId: INPUT_INVALID | Source-verified (`ui_focus_handler` type check precedes bridge). |
| 18 | ui_reveal with anchor "middle": INPUT_INVALID | Source-verified (anchor check precedes bridge). |
| 19 | ui_focus with no windowId: PLUGIN_UNAVAILABLE | Source-verified (clear-focus path still needs a bridge). |
| 20-25 | job_get, job_cancel, artifact_open, capabilities_describe, action_cancel, history_undo with unknown ids: NOT_FOUND | Convention; `job_get` shares the registry that returned NOT_FOUND in U9. Confirm. |

## 9. Live-shell rows (not in flow-gaps.jsonl)

These fail headless by design. Run them only in a flow with a shell attached:

```jsonl
{"method":"resources/read","params":{"uri":"semio://window"},"expect":"ok"}
{"method":"resources/read","params":{"uri":"semio://ui/active-context"},"expect":"ok"}
{"method":"resources/read","params":{"uri":"semio://ui/selection"},"expect":"ok"}
{"method":"resources/read","params":{"uri":"semio://ui/agent-messages"},"expect":"ok"}
{"name":"ui_focus","arguments":{},"expect":"ok"}
{"name":"ui_reveal","arguments":{"anchor":"left","path":["artifacts"]},"expect":"ok"}
{"name":"conversation_reply","arguments":{"text":"live shell probe","complete":true},"expect":"ok"}
```

Unverified: whether `["artifacts"]` is a valid panel path. `semio://window/{windowId}` needs a real window id, which this list cannot supply. `semio://ui/agent-messages` is read-once and may return an empty list on the second read.

## 10. Not done

- No source was edited and no tools were re-run. Every stored result above comes from files in `🗑️generated/`.
- The ticket was not reopened or closed through `repo` ticket tools. Run `ticket_reopen` / `ticket_close` if this audit should be recorded there.
- The proposed rows are not executed. Run `🧪️flow-gaps.jsonl` headless with `🐍️probe-flow.py` to confirm the convention-based expectations.

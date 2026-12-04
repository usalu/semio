# 🔎️ Flow Fixture Audit

Read-only audit of the three flow fixtures against the semio OS MCP tool input schemas. No fixture needed an edit.

## Scope and sources

- Fixtures: `🧪️flow-e2e.jsonl`, `🧪️flow-note-actions.jsonl`, `🧪️flow-stdio-txt.jsonl` (driven by `🐍️probe-flow.py`).
- Tool input schemas: `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🧬️schema/🔣️.json` (`$defs`), plus the Rust registration in `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🦀️.rs` (`GATEWAY_TOOL_NAMES`, `Tool::new` calls) and the tool-schema constructors in `🧬️schema/🧭️core-and-mutation-tool-schemas/🦀️.rs`, `🧬️schema/📄️artifact-tool-schemas/🦀️.rs` and `💡️inference/`/`🧬️schema/💡️inference-tool-schemas/🦀️.rs`.
- Action declarations: `🧰️framework/🔨️modules/🛂️manifest/🕹️actions/⏪️history-and-host-event-actions/🦀️.rs` (`framework.createAlternative`, `framework.commitCheckpoint`, and the other history verbs).
- The semio MCP server was not reachable from this session (CONNECT_TIMEOUT), so the check is against the source schemas, not a live `tools/list`.

## Tool input schema check

| Tool | Required fields | Result in the three flows |
| --- | --- | --- |
| `capabilities_describe` | `capabilityId` | OK |
| `capabilities_search` | `query` | OK (`owner`, `limit` valid) |
| `context_resolve` | `locale` in `en`/`de` | OK |
| `artifact_create` | `artifactId`, `kind` | OK |
| `artifact_open`, `artifact_validate`, `artifact_snapshot`, `artifact_export` | `artifactId` | OK |
| `action_prepare` | `capabilityId`; `target` has `artifactRef` only (minProperties 1); `context.locale` and `context.terminology` enums `en`/`de`, `native`/`reuse` | OK |
| `action_invoke` | `preparedActionHandle` (all other fields optional, additionalProperties false) | OK |
| `action_cancel` | `preparedActionHandle` | OK |
| `transaction_begin` | `preparedHandles` (array of string) | OK |
| `transaction_commit`, `transaction_rollback` | `transactionHandle` | OK |
| `history_undo`, `history_redo` | `undoToken` | OK |
| `inference_list` | optional `artifactId` | OK |
| `inference_get` | `artifactId`, `inferenceSchema` | OK |
| `inference_run` | `artifactKind`, `inferenceSchema`, `documentGeneration`, `revision`, `cancellationId`, `workUnits`, `maximumElapsedMilliseconds`, `retainedPolicy` (all five keys) | OK; `workUnits` >= 1, `maximumElapsedMilliseconds` >= 1, `documentGeneration`/`revision` >= 0 |
| `inference_submit` | `documentId`, `documentGeneration`, `revision`, `cancellationId`, `workUnits`, `maximumElapsedMilliseconds`, `retainedPolicy` | OK |
| `inference_events`, `inference_cancel` | `jobHandle` (`after` optional, integer >= 0) | OK |
| `job_get`, `job_cancel` | `jobId` | OK |
| `conversation_reply` | `text` (`complete` boolean, optional) | OK |
| `resources/read` | `semio://workspace`, `semio://artifact/{id}/history` | OK (both URIs exist in the code) |

Field names and enums match the schemas in every call. No extra fields are present (every tool schema is `additionalProperties: false`).

## Action id check

| Action id | Declared input | Fixture usage | Result |
| --- | --- | --- | --- |
| `framework.createAlternative` | no args, so empty object | `"input":{}` | OK |
| `framework.commitCheckpoint` | no args, so empty object | `"input":{}` | OK |

Both are declared with `ActionDefinition::resumable_framework(...)` and no `with_args`. The fixtures in `🧪️flow-e2e.jsonl` and `🧪️flow-note-actions.jsonl` pass `"input":{}` for every `framework.*` prepare call. The earlier `{"name":…}` error is gone from these two files.

## Substitution references

Every `${name.path}` reference points to an earlier `"as"` label in the same file, and the referenced field exists in the producing schema:

- `fw*.preparedHandle` (`PreparedActionReport.preparedHandle`)
- `fwi.undoToken` (`InvocationReport.undoToken`)
- `tx*.transactionHandle` (`transaction_begin` output)
- `sub.jobHandle` (`inference_submit` output)
- `val.jobId` (`artifact_validate` output, optional in the schema)

## Findings

| File | Status | Notes |
| --- | --- | --- |
| `🧪️flow-e2e.jsonl` | No fixture error | All calls match the schemas. `framework.*` inputs are `{}`. |
| `🧪️flow-note-actions.jsonl` | No fixture error | Same as above. |
| `🧪️flow-stdio-txt.jsonl` | No fixture error | Single `artifact_create` call. |
| `🧪️flow-framework-capability.jsonl` | **Fixture error, not edited** | Lines 4, 6 and 7 send `"input":{"name":"alt1"}`, `{"name":"alt2"}`, `{"name":"alt3"}` to `framework.createAlternative`, whose input schema is `{}`. Same fix as the other flows: `"input":{}`. Outside the three files this audit was allowed to edit. |

## Runtime risks (not schema errors)

- `job_get` and `job_cancel` in `🧪️flow-e2e.jsonl` use `${val.jobId}`. `jobId` is optional in the `artifact_validate` output schema, so if the validate call returns synchronously, the probe sends the literal `<missing val.jobId>` string. The schema accepts it, so the call would fail at runtime, not at validation.
- `history_undo`/`history_redo` depend on `fwi.undoToken` from a `framework.createAlternative` invocation. The schema does not guarantee that `undoToken` is set for a history action.
- Kinds `s.note.note`, `s.stdio.txt` and `s.gis.gismap` and the inference schema `s.gis.gismap.inference` are plugin-declared strings. They match the names in the GIS grammar and the earlier successful note run, but were not re-verified against a live catalog.

## Edits made

None. The three named fixtures already conform to the schemas.

# 🔎️ Flow capability audit (read-only)

Scope: every line of `🧪️flow-*.jsonl` in this ticket, checked against the os-mcp tool schemas and the plugin descriptors.
Read-only: no file was edited, no build, test or `repo` command was run.

Paths below are relative to `/Users/ueli/Documents/semio`. Short forms used:

- `MCP` = `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp`
- `SCH` = `MCP/🧬️schema`
- `NOTE` = `✏️s/🔌️plugins/🗒️note`
- `NOTE-DESC` = `🌎️hub/🧩️compositions/🗒️note/🧩️component/🔣️.json`
- `TEXT-DESC` = `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🔤️text/🧩️component/🔣️.json`
- `GIS-DESC` = `🌎️hub/🧩️compositions/🌍️gis/🧩️component/🔣️.json`

Note on search scope: the note, stdio-text and GIS plugins are not under `🧰️framework/🛍️products`. Their definitions are in `✏️s/🔌️plugins/` (sources) and `🌎️hub/🧩️compositions/` (descriptors). The framework capability derivation is in `🧰️framework/🛍️products/💻️os/...`.

## 1. Verdict summary

| Item | Verdict |
|---|---|
| Tool names (28 gateway tools) | All match `GATEWAY_TOOL_NAMES` (`MCP/🦀️.rs:62-90`) |
| Input field names of all tools in the flows | All match the input schemas (`SCH/...`), except the note rename step |
| `framework.createAlternative`, `framework.commitCheckpoint`, `framework.undo`, `framework.redo` | Valid capability ids |
| Note rename capability (`rename note title` / `newTitle`) | MISMATCH: no such capability exists. Only the mutation `rename-note` with payload `newTitle` exists, and it is not exposed as a capability |
| Stdio `s.stdio.txt`, `artifact:native`, `artifact:out` | Match |
| GIS `s.gis.gismap`, `s.gis.gismap.inference`, payload omitted | Match |
| Harness-only fields (`as`, `expect`, `attempts`, `interval`, `until`, `method`, `params`) | Not MCP arguments. Used by the flow runner, not validated by the tool schemas |

## 2. Definitions used

| Id or field | Definition | Notes |
|---|---|---|
| Tool names | `MCP/🦀️.rs:62-90` (`GATEWAY_TOOL_NAMES`), registrations at `MCP/🦀️.rs:270-319` | All 28 names present |
| `capabilities_search` input (`query`, `owner`, `limit`) | `SCH/🧭️core-and-mutation-tool-schemas/🦀️.rs:37` | `owner` filter = plugin id, `MCP/🔎️search/🦀️.rs:60-61` |
| `capabilities_search` output `results[].capabilityId` | `SCH/📋️reports/🦀️.rs:152-153` (`SearchHit.capability_id`, camelCase) and `capabilities_search_output_shape` (`results` wrapper) | |
| `capabilities_describe` input (`capabilityId`) | `SCH/🧭️core-and-mutation-tool-schemas/🦀️.rs:70` | |
| `context_resolve` input (`locale` enum en/de, `terminology`) | `SCH/🧭️core-and-mutation-tool-schemas/🦀️.rs:86` | |
| `action_prepare` input (`capabilityId`, `input`, `target`, `context`) | `SCH/🧭️core-and-mutation-tool-schemas/🦀️.rs:125` | `target` = `action_target_shape` (`:104`), needs `artifactRef` |
| `context` shape | `action_context_shape` (`:108`) from `🧰️framework/🔨️modules/🛂️manifest/🪟️view-context/🧬️schema/🔣️.json` | required `locale`, `terminology`; `terminology` enum `native`/`reuse` |
| `action_invoke` input | `SCH/🧭️core-and-mutation-tool-schemas/🦀️.rs:133` | `preparedActionHandle` |
| Handle tools (`action_cancel`, `transaction_commit`, `transaction_rollback`, `history_undo`, `history_redo`) | `SCH/🧭️core-and-mutation-tool-schemas/🦀️.rs:162` (`handle_input_shape`, one branch per field) and `MCP/🦀️.rs:284-319` | Fields `preparedActionHandle`, `transactionHandle`, `undoToken` |
| `transaction_begin` input (`preparedHandles[]`) | `SCH/🧭️core-and-mutation-tool-schemas/🦀️.rs:177` | Output `transactionHandle`: `MCP/🦀️.rs:197` |
| `PreparedActionReport.prepared_handle` (wire `preparedHandle`) | `SCH/📋️reports/🦀️.rs:133-134` (`rename_all = camelCase`) | |
| `InvocationReport.undo_token` (wire `undoToken`) | `SCH/📋️reports/🦀️.rs:82-91` | |
| `artifact_open` input (`artifactId`) | `SCH/📄️artifact-tool-schemas/🦀️.rs:7` | |
| `artifact_create` input (`artifactId`, `kind`, `initial`) | `SCH/📄️artifact-tool-schemas/🦀️.rs:59` | Output has `jobId` (`:67`) |
| `artifact_validate` input / output (`jobId`) | `SCH/📄️artifact-tool-schemas/🦀️.rs:78`, output `:82-100` | |
| `artifact_snapshot` input | `SCH/📄️artifact-tool-schemas/🦀️.rs:105` | |
| `artifact_export` input (`artifactId`, `format`) | `SCH/📄️artifact-tool-schemas/🦀️.rs:126` | `format` optional |
| `artifact_export` format check | `MCP/🗿️artifact/🦀️.rs:459-466` (`unknown_export_format`: format must be declared by an installed kind), `MCP/🗿️artifact/🦀️.rs:348` (handler) | |
| `artifact:native` port | `🧰️framework/🔨️modules/🛂️manifest/🕹️actions/🗃️utility-tool-and-document-actions/🦀️.rs:117` (`NATURAL_FILE_PORT_ID`), offered when the app declares `saveArtifactFile`: `MCP/🏠️workspace/🧩️artifact-app-frames/🦀️.rs:335-342` | |
| `artifact:out` port | Offered by every app: `MCP/🏠️workspace/🧩️artifact-app-frames/🦀️.rs:342` | |
| `inference_list` input (`artifactId`, `inferenceSchema`, `limit`, `cursor`) | `SCH/💡️inference-tool-schemas/🦀️.rs:7` | |
| `inference_get` input (`artifactId`, `inferenceSchema`, both required) | `SCH/💡️inference-tool-schemas/🦀️.rs:32` | |
| `inference_submit` input | `SCH/💡️inference-tool-schemas/🦀️.rs:62`, `$defs.InferenceSubmitInput` in `SCH/🔣️.json` | Required: `documentId`, `documentGeneration`, `revision`, `cancellationId`, `workUnits`, `maximumElapsedMilliseconds`, `retainedPolicy` |
| `inference_run` input | `SCH/💡️inference-tool-schemas/🦀️.rs:109`, `$defs.InferenceRunInput` in `SCH/🔣️.json` | Required: `artifactKind`, `inferenceSchema`, `documentGeneration`, `revision`, `cancellationId`, `workUnits`, `maximumElapsedMilliseconds`, `retainedPolicy` |
| `retainedPolicy` (5 axes) | `$defs.InferenceRetainedPolicy` in `SCH/🔣️.json` | All five required |
| `inference_events` / `inference_cancel` input (`jobHandle`, `after`) | `SCH/💡️inference-tool-schemas/🦀️.rs:72` | Output `jobHandle`: `MCP/💡️inference/📤️submit-and-guest-jobs/🦀️.rs:43` |
| `inference_submit` output `job` | `MCP/💡️inference/📤️submit-and-guest-jobs/🦀️.rs:43` (`job` = `InferenceJobPageV1`), `job_id` serialized as `jobId`: `MCP/💡️inference/💼️jobs/📡️hub-wire/🦀️.rs:75-77` | |
| `conversation_reply` input (`text` required, `replyId`, `inReplyTo`, `complete`) | `SCH/🖥️ui-and-catalog-tool-schemas/🦀️.rs:47` | |
| `job_get` / `job_cancel` input (`jobId`) | `SCH/🖥️ui-and-catalog-tool-schemas/🦀️.rs:78` and `:86` | Handler: `MCP/🖥️ui/🦀️.rs:65-80` |
| Framework capability id scheme `framework.<actionId>` | `MCP/🗂️catalog/♻️framework-dedup/🦀️.rs:86-89` (actions), `:106` (commands) | |
| Framework history actions | `🧰️framework/🔨️modules/🛂️manifest/🕹️actions/⏪️history-and-host-event-actions/🦀️.rs:12` (`commitCheckpoint`), `:15` (`createAlternative`), also `undo`, `redo`, `checkoutCheckpoint`, `switchAlternative` | `createAlternative` takes no args |
| Plugin capability id scheme | `MCP/🗂️catalog/📚️catalog-compile/🦀️.rs:108` (`{plugin}.{app}.{action}`), `:115` (`{plugin}.{app}.cmd.{command}`) | |
| `search` filters | `MCP/🔎️search/🦀️.rs:60-61` (owner = plugin id), `:205` (any-term BM25 hit, score > 0) | No minimum score, so a query always returns the best-scoring note verb |
| Note plugin id and editor app | `NOTE-DESC` `manifest.pluginId = "note"`, app `s.note.note@1/*#editor`, dialect `s.note.note` | |
| Note rename mutation | `NOTE/🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/📜️document/🧬️schema/🧬️mutations/🏷️rename-note/🦀️.rs:9-18` | Rust `RenameNote { new_title }`, DSL keyword `rename-note`, camelCase wire `newTitle`. Receiving schema also uses `newTitle` |
| Note descriptor actions | `NOTE-DESC`: only editor actions such as `addBlock`, `setGridVisible`, `moveBlock`, `patchBlocks`, `commitCheckpoint`, `createAlternative`, `undo`, `redo` | No `rename`, `title` or `newTitle` anywhere in this file |
| Stdio text app | `TEXT-DESC` `manifest.apps[6]` = `s.stdio.txt@utf-8/*#editor`, app-level `commands[9]` = `saveArtifactFile` | Declares the natural-file port, so `artifact:native` is offered |
| Stdio text kind | `TEXT-DESC` `apps[6].dialect.artifactKind = "s.stdio.txt"` | |
| GIS kind and inference | `GIS-DESC` `contributions.inferenceServices[0]`: `artifactKind = "s.gis.gismap"`, `inferenceSchema = "s.gis.gismap.inference"` | Payload contract `inputSchema` has `maxProperties: 0`, so payload may be omitted |

## 3. Per-line audit

Legend: OK = name and fields match the definitions above. MISMATCH = wrong id or field. Harness = runner field, not an MCP argument.

### 3.1 `🧪️flow-e2e.jsonl` (41 lines)

| # | Tool | Arguments in flow | Verdict | Notes |
|---|---|---|---|---|
| 1 | capabilities_describe | `capabilityId: framework.createAlternative` | OK | `attempts`, `interval`, `until` are Harness. `framework.createAlternative` = `…history-and-host-event-actions/🦀️.rs:15` |
| 2 | context_resolve | `locale: en` | OK | `SCH/…core…/🦀️.rs:86` |
| 3 | artifact_create | `artifactId, kind: s.note.note` | OK | `SCH/📄️…/🦀️.rs:59`; `s.note.note` = `NOTE-DESC` dialect |
| 4 | artifact_open | `artifactId` | OK | `SCH/📄️…/🦀️.rs:7` |
| 5 | artifact_validate | `artifactId` | OK | `SCH/📄️…/🦀️.rs:78` |
| 6 | artifact_snapshot | `artifactId` | OK | `SCH/📄️…/🦀️.rs:105` |
| 7 | artifact_export | `artifactId` | OK | `format` optional |
| 8 | resources/read | `uri: semio://artifact/e2e-note-1/history` | OK | `MCP/🗿️artifact/🦀️.rs:89` uses this URI |
| 9 | action_prepare | `capabilityId, target.artifactRef, input {}, context{locale,terminology:native}` | OK | `SCH/…core…/🦀️.rs:125`, `:108` |
| 10 | action_invoke | `preparedActionHandle: ${fw.preparedHandle}` | OK | `preparedHandle` = `prepared_handle` camelCase, `SCH/📋️reports/🦀️.rs:134` |
| 11 | capabilities_search | `query: rename note title, owner: note, limit: 1` | MISMATCH (semantic) | Fields valid. No rename capability exists in the note plugin (see section 4). Result will be an unrelated note verb |
| 12 | action_prepare | `capabilityId: ${renamecap.results.0.capabilityId}, input: {newTitle}` | MISMATCH | `newTitle` is the correct wire name of the mutation payload, but no capability declares it. See section 4 |
| 13 | action_invoke | `preparedActionHandle: ${rn.preparedHandle}` | OK (cascade) | Will fail or act on the wrong capability if step 12 resolved wrongly |
| 14 | history_undo | `undoToken: ${rni.undoToken}` | OK | `undoToken` = `undo_token` camelCase, `SCH/📋️reports/🦀️.rs:91` |
| 15 | history_redo | `undoToken` | OK | `MCP/🦀️.rs:319` |
| 16 | action_prepare | `framework.createAlternative` (fw2) | OK | |
| 17 | action_prepare | `framework.createAlternative` (fw3) | OK | |
| 18 | transaction_begin | `preparedHandles: [fw2, fw3]` | OK | `SCH/…core…/🦀️.rs:177`; output `transactionHandle` `MCP/🦀️.rs:197` |
| 19 | transaction_rollback | `transactionHandle` | OK | `MCP/🦀️.rs:305` |
| 20 | action_prepare | `framework.commitCheckpoint` (fw4) | OK | `…history-and-host-event-actions/🦀️.rs:12` |
| 21 | transaction_begin | `preparedHandles: [fw4]` | OK | |
| 22 | transaction_commit | `transactionHandle` | OK | `MCP/🦀️.rs:298` |
| 23 | action_prepare | `framework.createAlternative` (fw5) | OK | |
| 24 | action_cancel | `preparedActionHandle` | OK | `MCP/🦀️.rs:284` |
| 25 | artifact_validate | `artifactId` (as val) | OK | Output `jobId` present in schema |
| 26 | job_get | `jobId: ${val.jobId}` | OK | `SCH/🖥️ui-and-catalog…/🦀️.rs:78` |
| 27 | job_cancel | `jobId`, expect PRECONDITION_FAILED | OK | Field matches. Expected error is runtime behaviour, not checked |
| 28 | artifact_create | `artifactId: e2e-txt-1, kind: s.stdio.txt` | OK | `TEXT-DESC` `apps[6]` |
| 29 | artifact_export | `format: artifact:native` | OK | Offered because `apps[6].commands[9]` = `saveArtifactFile`; `NATURAL_FILE_PORT_ID` `…utility-tool-and-document-actions/🦀️.rs:117` |
| 30 | artifact_create | `kind: s.gis.gismap` | OK | `GIS-DESC` app `s.gis.gismap@1/*#editor` |
| 31 | inference_list | `artifactId` | OK | `SCH/💡️…/🦀️.rs:7` |
| 32 | inference_run | `artifactId, artifactKind, inferenceSchema, documentGeneration, revision, cancellationId, workUnits, maximumElapsedMilliseconds, retainedPolicy{5 axes}` | OK | All required fields present. No `payload` is correct for GIS (`maxProperties: 0`) |
| 33 | inference_get | `artifactId, inferenceSchema` | OK | `SCH/💡️…/🦀️.rs:32` |
| 34 | inference_submit | `documentId, inferenceSchema, documentGeneration, revision, cancellationId, workUnits, maximumElapsedMilliseconds, retainedPolicy` | OK | `$defs.InferenceSubmitInput`; `documentId` is correct (not `artifactId`) |
| 35 | inference_cancel | `jobHandle: ${sub.jobHandle}` | OK | `SCH/💡️…/🦀️.rs:72`; output `jobHandle` `💡️inference/📤️…/🦀️.rs:43` |
| 36 | inference_events | `jobHandle` | OK | |
| 37 | inference_cancel | `jobHandle`, expect PRECONDITION_FAILED | OK | |
| 38 | inference_submit | `documentId`, … (sub2) | OK | |
| 39 | job_cancel | `jobId: ${sub2.job.jobId}` | OK | `job` = `InferenceJobPageV1`, `job_id` → `jobId` (`💡️inference/💼️jobs/📡️hub-wire/🦀️.rs:75-77`). Guest jobs use `job_registry()` (`💡️inference/📤️…/🦀️.rs:33`) |
| 40 | conversation_reply | `text, complete: true` | OK | `SCH/🖥️ui-and-catalog…/🦀️.rs:47` |
| 41 | resources/read | `uri: semio://workspace` | OK | `MCP/🏠️workspace/🛂️gateway-backend/🏛️gateway-backend-impl/🦀️.rs:45` |

### 3.2 `🧪️flow-framework-capability.jsonl` (13 lines)

| # | Tool | Verdict | Notes |
|---|---|---|---|
| 1 | capabilities_describe `framework.createAlternative` | OK | |
| 2 | artifact_create `flow-note-1`, `s.note.note` | OK | |
| 3 | action_prepare `framework.createAlternative` | OK | |
| 4 | action_invoke `preparedActionHandle` | OK | |
| 5 | capabilities_search `rename note title`, owner note | MISMATCH (semantic) | Same as e2e line 11 |
| 6 | action_prepare `${renamecap…}`, `input: {newTitle}` | MISMATCH | Same as e2e line 12 |
| 7 | action_invoke `${rn.preparedHandle}` | OK (cascade) | |
| 8-9 | action_prepare `framework.createAlternative` (fw2, fw3) | OK | |
| 10 | transaction_begin | OK | |
| 11 | transaction_rollback | OK | |
| 12 | history_undo `${rni.undoToken}` | OK (cascade) | `rni` is only valid if step 6 resolved a real capability |
| 13 | history_redo | OK (cascade) | |

### 3.3 `🧪️flow-note-actions.jsonl` (26 lines)

Same sequence as section 3.1 lines 1-2, 3-6 (no export), 8-24, 25 (`artifact_validate`), and `conversation_reply` / `resources/read`. Only mismatch: capabilities_search (line 10) and action_prepare `rn` (line 11), identical to the rename analysis in section 4. Every other line is OK, with `e2e-note-2` as the artifact id.

### 3.4 `🧪️flow-no-artifact.jsonl` (10 lines)

| # | Tool | Verdict | Notes |
|---|---|---|---|
| 1 | capabilities_search `note`, owner note, limit 5 | OK | |
| 2 | inference_list `e2e-probe-1` | OK | Fields valid. Artifact does not exist, which is a runtime outcome |
| 3 | inference_run (no artifact, all required fields) | OK | |
| 4 | inference_get | OK | |
| 5 | inference_submit | OK | |
| 6 | inference_events `${sub.jobHandle}` | OK | Depends on line 5 succeeding |
| 7 | inference_cancel | OK | |
| 8 | conversation_reply | OK | |
| 9 | resources/read `semio://workspace` | OK | |
| 10 | artifact_create `e2e-txt-2`, `s.stdio.txt` | OK | |

### 3.5 `🧪️flow-note-create-build.jsonl` (1 line)

| # | Tool | Verdict | Notes |
|---|---|---|---|
| 1 | artifact_create `gp-note-1`, `s.note.note` | OK | `attempts` and `interval` are Harness |

### 3.6 `🧪️flow-note-create.jsonl` (1 line)

| # | Tool | Verdict | Notes |
|---|---|---|---|
| 1 | artifact_create `e2e-note-2`, `s.note.note` | OK | |

### 3.7 `🧪️flow-note-export.jsonl` (2 lines)

| # | Tool | Verdict | Notes |
|---|---|---|---|
| 1 | artifact_create `exp-note-1`, `s.note.note` | OK | |
| 2 | artifact_export `exp-note-1` (no format) | OK | Note app declares no `saveArtifactFile`, so only `artifact:out` applies. Default format is valid |

### 3.8 `🧪️flow-stdio-txt.jsonl` (4 lines)

| # | Tool | Verdict | Notes |
|---|---|---|---|
| 1 | artifact_create `e2e-txt-x`, `s.stdio.txt` | OK | |
| 2 | artifact_open | OK | |
| 3 | artifact_export `format: artifact:native` | OK | Declared by `s.stdio.txt` editor (`TEXT-DESC` `apps[6].commands[9]`) |
| 4 | artifact_export `format: artifact:out` | OK | Offered by every app (`MCP/🏠️workspace/🧩️artifact-app-frames/🦀️.rs:342`) |

## 4. Note rename: the known guess

Flow usage: `capabilities_search` with `query: "rename note title"`, `owner: "note"`, `limit: 1`, then `action_prepare` with `capabilityId` taken from `results.0.capabilityId` and `input: { "newTitle": "…" }`.

Findings:

1. **No rename capability exists.** `NOTE-DESC` contains only editor actions (`addBlock`, `setGridVisible`, `moveBlock`, `patchBlocks`, `commitCheckpoint`, `createAlternative`, `undo`, `redo`, …). No `rename`, `title` or `newTitle` appears in the file. Plugin capability ids are derived as `{plugin}.{app}.{action}` (`MCP/🗂️catalog/📚️catalog-compile/🦀️.rs:108`), so no note capability can carry a title input.
2. **The search cannot fail a mismatch.** The owner filter matches plugin id `note` (`MCP/🔎️search/🦀️.rs:60-61`), and the BM25 search keeps any hit with score > 0 (`:205`). `limit: 1` therefore returns the best-scoring note verb, which is not a rename. `results.0.capabilityId` is not a rename capability.
3. **The field name `newTitle` is correct at the mutation level.** The mutation is `rename-note`, Rust `RenameNote { new_title: Option<String> }` with `#[serde(rename_all = "camelCase")]`, so the wire name is `newTitle` (`NOTE/🗿️artifacts/🗒️note/🏅️standards/🔖️1/🪆️subsets/📜️document/🧬️schema/🧬️mutations/🏷️rename-note/🦀️.rs:9-18`). It is not `title` or `newName`. It is not exposed as a capability, so the MCP layer cannot reach it.
4. **Correct id today: none.** The flow must either use a real capability id, or the note descriptor must expose a rename action first.

Suggested fix (not applied, read-only audit): add an editor action such as `renameNote` with one text arg `newTitle` in `NOTE-DESC`, mapped to `rename-note`. The expected capability id then follows `{plugin}.{app}.{action}`, namely `note.s.note.note@1/*#editor.renameNote`. The flow should use that exact id and drop the `capabilities_search` step. Confirm the app-id spelling against the compiled catalog before use.

## 5. Caveats

- Static check only. Runtime results (for example `NOT_FOUND`, `PRECONDITION_FAILED`, or the BM25 top hit) were not executed.
- `framework.createAlternative` and `framework.commitCheckpoint` take no input args (`…history-and-host-event-actions/🦀️.rs:12,15`), so `input: {}` is valid.
- `job_cancel` on the inference guest job (`sub2.job.jobId`) is expected to work because guest jobs register in `job_registry()`. Not run.
- `artifact:native` for `s.stdio.txt` relies on the editor app declaring `saveArtifactFile`. Verified in the descriptor; the runtime port list was not queried.

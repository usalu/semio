# Flow failures: no-artifact #3 and framework-capability #2

Sources: `🗑️generated/c31-chain.txt` (latest chain), `🗑️generated/c25-no-artifact.txt`, `🗑️generated/c25-framework-capability.txt`, `🔎️inference-run-kind-2026-12-10.md`. Gateway paths are under `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/`. The semio MCP server failed to connect (CONNECT_TIMEOUT) during this investigation, so nothing was re-run live; conclusions rest on source, committed schema and the recorded outputs.

## 1. no-artifact line 3: `inference_run` expected NOT_FOUND, got INPUT_INVALID

**Verdict: the flow expectation is correct. The running gateway binary serves a stale `inference_run` schema. Not a source bug.**

- The flow call (`🧪️flow-no-artifact.jsonl` line 3) passes `artifactId`, `inferenceSchema`, `documentGeneration`, `revision`, `cancellationId`, `workUnits`, `maximumElapsedMilliseconds`, `retainedPolicy`, and no `artifactKind`.
- Committed contract (HEAD commit `0aa757588225`, Dec 11): `InferenceRunInput` drops `artifactKind`, `artifactId` becomes required, `additionalProperties: false`. See `🧬️schema/🔣️.json:2220` (required list about lines 2264-2272), mirrored in `🧬️schema/🟦️.ts:579` and in `🧬️schema/💡️inference-tool-schemas/🦀️.rs:109-114`. The ticket note `🔎️inference-run-kind-2026-12-10.md` records this exact change. The previous contract (`9b948fc54a42`, and earlier) required `artifactKind`.
- The argument gate runs before any handler: `🧭️protocol/🦀️.rs:22-29` (`rejected_arguments`, INPUT_INVALID with the validator message), called at `🧭️protocol/🦀️.rs:38`.
- The flow's arguments satisfy the committed schema, so the gate passes. The handler then runs `💡️inference/🏃️run-handler/🦀️.rs:104` (artifactId check) and `:114` (`resolve_document_inference_service`).
- The resolver (`🔐️service-resolution-and-authorization/🦀️.rs:41-44`, then `💼️jobs/🦀️.rs:41-64`) gives NOT_FOUND when no service matches the artifact kind (`💼️jobs/🦀️.rs:46-49`). `e2e-probe-1` is kind `os.agent.probe/v1` with `declared: []`, and the same resolver already returns NOT_FOUND for `inference_get`/`inference_submit` in the same run (c25 and c31). So the correct answer for `inference_run` is NOT_FOUND.
- The INPUT_INVALID comes from the served binary. `🗑️generated/c25-no-artifact.txt` line for `inference_run` reads: `INPUT_INVALID ... validation failed: $: missing required property artifactKind`. That is exactly the pre-`0aa75758` schema. The c14 run (SIDE_EFFECT_REJECTED with `artifactKind` passed) is older still.
- Law and quick tests agree with the expectation: `💡️inference/🧪️tests/💼️inference-service-law/🟦️.ts:34` (zero matches gives NOT_FOUND) and `💡️inference/🧪️tests/🔬️quick/🦀️.rs:401-440`.

**Fix:** rebuild and restart the semio MCP server from the current tree so it serves the committed `InferenceRunInput`. No change to the flow file or the gateway source is needed. Once it is current, line 3 should pass as NOT_FOUND. Note: `inference_run` also accepts `pluginId`, which is not needed here.

## 2. framework-capability line 2: `artifact_create` returned PRECONDITION_FAILED

**Verdict: not the plugin component model. The flow reuses a fixed `artifactId` (`flow-note-1`) that already exists, and the gateway refuses duplicates as designed.**

- Flow line 2 (`🧪️flow-framework-capability.jsonl`): `artifact_create` with fixed `artifactId: "flow-note-1"`, `kind: "s.note.note"`, `attempts: 20`, `interval: 15`, `expect: ok`.
- Reply (`🗑️generated/c25-framework-capability.txt`): `PRECONDITION_FAILED`, `message: "artifact \`flow-note-1\` already exists"`, `retryable: false`.
- Source: `🗿️artifact/🦀️.rs:25-29`, which returns `PreconditionFailed` when the id is in `workspace_artifact_ids()`. The quick test `🗿️artifact/🧪️tests/🔬️quick/🦀️.rs:163-165` asserts exactly this behavior, and the fixture `🗿️artifact/🧪️tests/🧫️fixtures/🌱️create-initial-content-law.json` (`duplicateCode`) agrees.
- The duplicate check runs before plugin and model resolution (`🗿️artifact/🦀️.rs:33-38`, `installed_artifact_kinds`). So this reply says nothing about whether the note component model exists.
- Not the model-missing class. The model-missing class is `PLUGIN_UNAVAILABLE` with `details.cause: "model-missing"` (README.md:31; `📡️stdio/📦️component-models/🔣️.json:43-59`). It appears in this ticket only for `stdio-text` in `flow-no-artifact` line 8. The retry loop in `🐍️probe-flow.py:118` stops on `retryable: false`, so the 20 x 15 s attempts were wasted on a terminal refusal.

**Related downstream failure (line 3 and later `action_prepare` calls):** `PLUGIN_UNAVAILABLE` "no artifact this workspace has bound; open it first" comes from `🏠️workspace/🔀️routing-and-shell-routed/🦀️.rs:397`. `flow-note-1` exists on disk but is not bound in this session, and the flow never calls `artifact_open`. That PLUGIN_UNAVAILABLE is retryable, but nothing in the flow binds the artifact, so retries cannot succeed.

**Fix:**
1. Make the id unique per run, as the e2e flows already do for `e2e-txt-${run}`: `artifactId: "flow-note-${run}"`. Or, if the duplicate itself is the thing under test, expect `PRECONDITION_FAILED` on a second create and stop retrying it.
2. Add `artifact_open` for the artifact before the first `action_prepare` in that flow.
3. Do not put `attempts` on `artifact_create` when the failure is a terminal refusal.

## Summary

| Item | Expectation | Root cause | Owner | Fix |
|---|---|---|---|---|
| no-artifact #3 | NOT_FOUND (correct) | Served binary still has pre-`0aa75758` `InferenceRunInput` requiring `artifactKind` | Build/launch (stale binary) | Rebuild and restart the semio MCP server |
| framework-capability #2 | ok (wrong for a reused id) | Fixed `flow-note-1` already exists, `artifact_create` refuses duplicates | Flow file | Unique id per run, drop retry on terminal refusal |
| framework-capability #3+ | ok | Artifact never bound in session (no `artifact_open`) | Flow file | Add `artifact_open` before `action_prepare` |

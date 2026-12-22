# Artifact export post-publication preflight

The existing narrow positive fixture is `🧪️flow-note-export.jsonl`: it creates a unique `s.note.note` and exports it, expecting success for both. The December 17 live Note report records this two-call regression passing with a 727-byte payload in 102.61 seconds; that is historical evidence, not proof for the new model or native binary. It needs the admitted Note catalog and component model. The generic fixture instead expects `PRECONDITION_FAILED` before the export job starts, while the text fixture needs the unrelated stdio-text component model. No model-free successful export is established.

The configured `.mcp.json` launches the stock semio route with `workspace.read,artifact.write,inference.execute,ui.observe,ui.control,conversation.write`; this covers creating and exporting. The export path resolves the owner plugin and media port, performs the real export, and on success calls the repaired `finish_artifact_job` with the session owner. A successful export exercises that call; assert that the structured export result has a nonempty `jobHandle` and matches the created artifact. The fixture checks success only, and does not resolve the handle in its originating session or check a different owner. Do not claim those broader properties from this fixture alone; the authored Rust owner tests cover those separately.

After publication, from the repository root, supply the actual previous digest and retain the output and diagnostics inside this ticket:

```sh
TICKET=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/SEMIO-MCP-WORKING-END-TO-END"
PROBE_PREVIOUS_PUBLICATION="<previous-64-hex-digest>" PROBE_FOLDER="$PWD/$TICKET/🗑️generated/export-note-workspace" PROBE_STDERR="$PWD/$TICKET/🗑️generated/export-note.err" repo tools exec --light python3 -- -B "$TICKET/🐍️probe-flow.py" "$TICKET/🧪️flow-note-export.jsonl" 1200 > "$TICKET/🗑️generated/export-note.jsonl"
```

The harness first confirms a live context, then waits for a changed serving-publication receipt before executing either fixture row. Check that the emitted `publication.digest` equals the exact newly published digest; merely differing from the prior digest is insufficient. Verify both rows report `outcome: ok`, the export `reply.artifactId` matches create, and `reply.jobHandle` is a nonempty string. The 1200-second bound includes startup, publication and both calls. No probe or build was run during this preflight.

## SDK replay addition

Changed ticket `sdk-check.mjs` to accept `--note-export` only with explicit `--configured --note` and without `--inventory-only`. The existing ticket-local temporary workspace and configured SDK client perform the real Note export in the same session, verify artifact/plugin/format, nonempty canonical base64 bytes and exact SHA-256 provenance, and immediately resolve the returned session handle with `job_get`, checking successful export and the matching result binding. Existing `SEMIO_SDK_EXPECTED_DIGEST` can pin the exact newly published binary. This positive same-session read does not prove rejection by a different session.

Validation: test-first source-presence check failed before the change; `repo tools exec --light node -- --check` passed afterward, and an isolated Node verifier exercised one independent valid byte fixture and six corruptions. No live SDK replay or build was launched. Touched files for this task: `sdk-check.mjs` and this report.

## Bounded cold-model replay

`sdk-check.mjs` accepts `SEMIO_SDK_NOTE_RPC_TIMEOUT_MS` (1–2147483647 ms, default 240000) and `SEMIO_SDK_NOTE_MODEL_RETRY_MS` (0–2147483647 ms, default 120000). They are decimal integer milliseconds; malformed and out-of-range values fail before gateway launch. The first is a per-request SDK timeout; the second is an absolute window for retrying Note `artifact_create` only after a response explicitly marks `model-missing` retryable. Each call may itself take its full RPC timeout. Retry delay is bounded by the remaining window; all other errors stay fatal, and exact publication digest preflight is unchanged.

The configured stdio gateway’s `🚪️gateway/🟦️.ts` recognizes the typed native missing-model response, forwards its truthful response, and queues `prepareModel`; on changed publication it swaps the server generation. The component-model catalog stage waits for successful catalog staging, and `🚀️child/🟦️.ts` invokes the real `repo run <project>:component-model:<mode>` child with cancellation and progress. Thus a cold response may precede a lengthy genuine staged build; a retry window does not itself extend a single SDK request deadline or convert a model-build failure into a retryable missing-model response.

Validation: test-first absence check failed, then Node syntax and focused default/boundary/malformed-input/retry-guard checks passed through `repo tools exec --light`. No gateway or build was launched. Changed `sdk-check.mjs` and this ticket report.

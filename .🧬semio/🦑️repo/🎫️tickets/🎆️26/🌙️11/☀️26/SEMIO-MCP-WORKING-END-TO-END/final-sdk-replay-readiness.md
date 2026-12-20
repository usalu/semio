# Final SDK Replay Readiness

At inspection, the canonical prototype executable and `.semio-artifact.json` under `.cache/b/r/m/published/6d3390d7b4aeb20c3436/prototype` were dated December 15. A configured warm gateway can serve an older retained executable during refresh, so startup or a tool count alone does not establish that the current native build was served. Wait for the actual new managed publication and use its verified 64-hex digest in the replay.

From the repository root, the focused final SDK command after genuine native and Note model publication is:

```sh
SEMIO_SDK_EXPECTED_DIGEST=<new-publication-sha256> SEMIO_SDK_LAUNCHER_TIMEOUT_MS=<admitted-startup-timeout-ms> repo tools exec --light node -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/SEMIO-MCP-WORKING-END-TO-END/sdk-check.mjs --configured --surface --note --note-history
```

Use the actual digest and a finite positive timeout. Do not set `SEMIO_OS_MCP_BIN` or `SEMIO_SDK_NOTE_MODEL` when verifying the stock route. The SDK waits for the exact serving digest before its checks, requires distinct native PIDs across restart, checks the full declared inventory and Note create/open/validate, action/history undo and redo, digest-bound snapshot and reopened persistence. It does not by itself exercise every tool, including export. `--inventory-only` deliberately skips the Note operations.

The raw `🐍️probe-flow.py` was corrected after this audit: with `PROBE_PREVIOUS_PUBLICATION` it validates initialization, performs and labels a retained context check, waits for a different serving digest, and only then executes flow calls. An unexpected error on a call without an explicit expectation now fails the flow; an explicit error expectation remains supported. The already-running probe had loaded the earlier code, so its result retains the original ordering limitation. A different digest alone is weaker than checking the exact expected digest; the SDK remains the exact-publication gate.

Verification: a pre-change neutral source-order check failed as expected; a lightweight Python fake transport then passed publication ordering, implicit failure, explicit error, and failed initialization checks. The sole source change was the ticket-local `🐍️probe-flow.py`. No real replay or compilation was performed.

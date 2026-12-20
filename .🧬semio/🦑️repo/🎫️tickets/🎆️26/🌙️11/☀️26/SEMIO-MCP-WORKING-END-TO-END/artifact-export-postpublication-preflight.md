# Artifact export post-publication preflight

The existing narrow positive fixture is `🧪️flow-note-export.jsonl`: it creates a unique `s.note.note` and exports it, expecting success for both. The December 17 live Note report records this two-call regression passing with a 727-byte payload in 102.61 seconds; that is historical evidence, not proof for the new model or native binary. It needs the admitted Note catalog and component model. The generic fixture instead expects `PRECONDITION_FAILED` before the export job starts, while the text fixture needs the unrelated stdio-text component model. No model-free successful export is established.

The configured `.mcp.json` launches the stock semio route with `workspace.read,artifact.write,inference.execute,ui.observe,ui.control,conversation.write`; this covers creating and exporting. The export path resolves the owner plugin and media port, performs the real export, and on success calls the repaired `finish_artifact_job` with the session owner. A successful export exercises that call; assert that the structured export result has a nonempty `jobHandle` and matches the created artifact. The fixture checks success only, and does not resolve the handle in its originating session or check a different owner. Do not claim those broader properties from this fixture alone; the authored Rust owner tests cover those separately.

After publication, from the repository root, supply the actual previous digest and retain the output and diagnostics inside this ticket:

```sh
TICKET=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/SEMIO-MCP-WORKING-END-TO-END"
PROBE_PREVIOUS_PUBLICATION="<previous-64-hex-digest>" PROBE_FOLDER="$PWD/$TICKET/🗑️generated/export-note-workspace" PROBE_STDERR="$PWD/$TICKET/🗑️generated/export-note.err" repo tools exec --light python3 -- -B "$TICKET/🐍️probe-flow.py" "$TICKET/🧪️flow-note-export.jsonl" 1200 > "$TICKET/🗑️generated/export-note.jsonl"
```

The harness first confirms a live context, then waits for a changed serving-publication receipt before executing either fixture row. Check that the emitted `publication.digest` equals the exact newly published digest; merely differing from the prior digest is insufficient. Verify both rows report `outcome: ok`, the export `reply.artifactId` matches create, and `reply.jobHandle` is a nonempty string. The 1200-second bound includes startup, publication and both calls. No probe or build was run during this preflight.

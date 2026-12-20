# Prototype Snapshot Publication

The MCP producer can capture prepared checkout sources, but its source-preparation authority currently accepts only an Original release invocation. Relaxing that guard alone would not avoid a live prototype build restarting when relevant sources change. `buildMcpArtifactV1` passes `liveSourceOrigin` for captured live sources: the native build owner watches live-origin source drift while Cargo runs, cancels on mismatch, and requires a completed live-origin proof before publishing.

The repository artifact owner maps the captured manifest to the live manifest's publication identity only with that issued live-origin proof. A snapshot-only build publishes under the snapshot manifest's separate identity, so the existing live gateway cannot simply consume it as its live managed prototype. No existing safe handoff from such a completed snapshot artifact into the live namespace was established. The genuine live native route remains the available path; no production source was changed in this investigation.

The focused snapshot fixture test also has existing stale expectations for inherited `lane-hold` events absent from the live producer. It was not altered because this investigation did not introduce the discrepancy.

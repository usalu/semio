# Spill Host Pressure

The spill bound used the logical directory envelope and could ignore pressure on its host filesystem. The pruning path now applies the authored spill policy to both logical and physical volume facts and uses the smaller result. The host facts use the existing cross-platform free-space port, including the Windows volume API. When host capacity is unavailable the existing logical bound remains in effect. Age, pending upload, and incoming-byte protections are unchanged.

A JSON fixture exercises pressured and roomy hosts against the existing independent Python oracle. The targeted `repo test-file` invocation was stopped after 70 seconds without a result. The subsequent repository-managed light Bun command ran all six tests with 1,027 assertions and passed. The native collector's `lanes::volume_bytes` already reads physical volume facts through the platform API. Native execution was not run for this repair.

For the scoped live store, the old collector reported a 4 GiB bound and retained 445,666,462 bytes. The repaired default path reported a zero-byte allowance at 323 MB free. Queue and recent-use protection kept the existing objects. A spool observation found 616 queued jobs, including 253 with spill entries. No job had reached the 24-hour expiry. The qualified uploader initially failed before draining because the current fleet schema omitted `fileEvents`.

After the file-event repair, the scoped drain completed and logged 616 → 613 queued jobs, no successful uploads, and 1,218 deferrals. The unit events classified deferrals as cache down. The repository MCP independently reached the read-write cache and received HTTP 503 on each of its three protocol probes. The drain recovered no physical space.

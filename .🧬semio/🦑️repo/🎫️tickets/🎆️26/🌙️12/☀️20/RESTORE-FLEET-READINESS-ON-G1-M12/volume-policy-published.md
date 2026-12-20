# Volume Policy Publication

After guarded local creation, `repo tools exec git -- diff -- <policy path>` produced no diff against the index. A later fleet mesh read on g1-server returned the policy with SHA-256 `cc9b0f5c04d1d2efc1942da4844ea064efb9191fb22b13549dfcdfc053e57c85`. This verifies that the observed server copy exists and matches the locally restored indexed bytes; it is not a permanent convergence guarantee.

The readiness log last reported the missing import at 16:43:20 UTC, then reported a readiness start at 16:43:37, scope discovery at 16:43:43, and adoption of the running repo-mcp stage at 16:43:49. The specific missing-policy blocker `g1-m12-1038` was resolved; the worker has not yet been shown ready. A new trampoline test run was started after the policy was restored and remained active at the last observation.

# Remodel workspace manifest drift

Native check 296 found the standalone workspace no longer listed the capture, reconstruction-ingest, reconstruction-vocabulary and thumbnail-staging members or their workspace dependencies. Their manifests still existed and named the standalone workspace. Those eight entries were restored from the verified 05:23:45 captured source while preserving other live content. The cause of the reversion and any manifest generator owner were not established.

The IO and reconstruction-session manifests had also reverted their runtime dependencies and mounted integration tests. Their exact missing entries were restored from the same capture; the artifact root already retained its serde and mesh dev dependencies. The reconstruction engine manifest had no missing lines compared with the capture.

The neutral closure oracle then passed all four members, runtime dependencies, mounted tests and the standalone lock, and stopped at the Hub lock’s missing reconstruct-to-capture edge. Lock reconciliation and native retry are owned by the integration lane; no locks were edited here.

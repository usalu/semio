# Native Artifact Capture ENOSPC

Fresh MCP run `20261220T234940709Z-22012-su07jf` compiled and emitted `semio-os-mcp`, then artifact source capture failed with `ENOSPC` on write before receipt recording. The owner stages under an exclusive lease, verifies actual compiler digests and source provenance, and atomically publishes (`native-build/🟦️.ts`, around lines 1694–1726); the failed staging did not commit.

The emitted compiler target path in lane `q8fbe51/t/3524ea97b52a177bd8c78fbb27f0fa9d/prototype` was absent after failure. The managed `published/8cd7c35cb43ff80f5f20/prototype` directory still held the earlier run's 451,930,224-byte executable and metadata, with local modification time 00:46 before this attempt. That older artifact cannot establish the newer build's output. The image reported 4,476 MiB free after automatic settlement.

Normal canonical task retry after enough capacity is available is the supported route; managed unit and content cache reuse is possible but exact fresh-byte reuse has not been demonstrated. No manual publication, receipt creation, storage mutation or new build was performed.

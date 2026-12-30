# Build graph codec audit

The live graph owner checkpoint and graph persistence modules imported a missing graph codec, which prevented live CLI boot and caused the repo launcher to select stored generation 2a66499d0f0e. The codec appeared in the shared worktree during this investigation, between 17:29:26 and 17:29:38 UTC on 2026-12-26. No codec files were edited by this investigation.

The landed module provides gzip compression, compressed and plain SHA-256 identities, length checks and bounded decompression. Existing language-independent fixture vectors and fflate interoperability tests cover its contract; the checkpoint integration test covers corrupt and oversized records. Repo MCP test-file was launched against both tests but did not return promptly. The claim listing returned no claims while reporting 2,193 pending entries, so it was not treated as conclusive ownership information.

The parent agent was notified to retry live site boot. Blocker g1-m02-337 records the missing module.

The owner-checkpoint module imported successfully using repo tools exec --light node after the file landed. The pending MCP test invocation was terminated after more than three minutes without a result; test success remains unverified.

# Promotion capacity contention

Negative probe `20261217T091738797Z-98704-8h7jg0` spent 88 seconds awaiting a 2,048 MB reservation while MCP install, tooling publication and later typecheck competed under real swap and compressed-memory pressure. It served a sound but drifted implementation while a promotion remained in flight. Two named files were held back at last proven bytes, and the task snapshot inventoried 193,883 files in 18.82 seconds. The command then failed because its captured implementation lacked `restoreMountedRepositoryRustV1`; this was not an actual proof-path validation result.

The measured opportunities are a shared single-flight promotion, an explicit freshness barrier for correctness-sensitive new recovery commands, incremental capture scoped to the real entry closure, and class-specific reservations learned from observed peaks while retaining host pressure safeguards. A fresh-target request should fail clearly or wait for its required implementation instead of silently running a sound older snapshot that lacks the requested owner.

At the bounded read-only sample, the c121, ddb and 96c5 snapshot directories existed as non-symlink directories with single-link regular `.snapshot.rows` files. This is path and file metadata only, not a current lease or digest proof. No process, snapshot, cache or storage state was changed.

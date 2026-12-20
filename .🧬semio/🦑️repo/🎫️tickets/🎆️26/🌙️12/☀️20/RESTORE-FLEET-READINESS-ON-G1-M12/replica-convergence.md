# Replica Convergence Evidence

`repo replica status --json` on g1-m12 reported a convergence record with `status: converged`, an empty `items` array and `atMs: 1797783069175`. At the later observation the daemon was running, synchronization enabled, store health `ok`, and shared-source trust verified at `1797782204636`. New events continued arriving from other origins, so this is a point-in-time record, not a claim that the fleet is permanently quiet.

The human-readable incoming count remained 815. The native replica engine documents that `queue.incoming` includes virtual index entries that a member intentionally leaves queued; `queue.checkout` excludes those entries and `.git` paths. Therefore a stable raw incoming number alone cannot prove a stalled checkout. Blocker `g1-m12-1029`, raised from that inference, was withdrawn. The convergence record is stronger evidence, though it does not prove that the earlier unavailable conflict blob was present in the replica store.

The readiness loop was still at repo-mcp with a previously reported missing captured export. The current source-transient pattern set does not visibly include the exact Bun `export ... not found in 'semio-source:...'` error; this observation does not establish why that captured module lacked the export or justify masking the failure.

# Fleet install retention latency

The producer awaits pruning after publishing a manifest. The unreferenced blob scan previously issued one stat at a time; the retained manifest and index validation remains serial and still stops blob pruning if any index is unavailable. The scan now uses the existing bounded install pack pool for independent candidates within each blob folder. Referenced blobs and the one-hour grace are unchanged; pool failures drain in-flight work before propagating.

A focused worker test covers the concurrency limit and draining in-flight work on failure. The existing install retention integration test covers referenced blobs and the grace period. A repo test-file invocation for the focused test did not complete in approximately 50 seconds and was cancelled to avoid competing with the sealed build. No result or measured speedup is claimed. The live process, caches and active build were not modified.

The focused worker test now uses explicit start, failure and release gates; it confirms the pool does not settle before blocked workers drain or start a fourth item. Both the focused test and the existing retained-blob/grace integration test passed via repo tools exec --light bun -- test on 2026-12-28 (one test each). The repo wrapper reported an installed contract/schema mismatch and used its embedded contract.

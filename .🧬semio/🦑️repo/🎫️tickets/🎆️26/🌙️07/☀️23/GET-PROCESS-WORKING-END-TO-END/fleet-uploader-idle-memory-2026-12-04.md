# Fleet Uploader Idle Memory

Observed 2026-12-04 00:17 CET on the local macOS host.

The Warden measured the detached Cargo unit uploader PID 28414 at 1,964 MB outside capacity grants. The operator status showed one uploader process and no children. The process had been running for 19 hours and its exact invocation pointed to sealed source `b0a2c774f55551eb`. The local spool was active and contained 52 Rust unit jobs, of which 46 had a future retry time at the sample. This is an observed footprint and workload. The exact amount that Bun can reclaim in production remains unmeasured.

The old process only attempted heap reclamation when the spool became empty. A spool can keep jobs on disk for retries or during an outage while no upload is active. The source now requests one full collection and shrink after active work settles and the scanner parks. Both the delayed-retry and outage branches reach that transition. The worker keeps its lease and durable spool. The marker is set only when actual work starts, so repeated polling alone cannot cause repeated collections.

The regression uses a local fake cache that rejects a write transiently. It keeps the job queued with a future retry time, and observes one collection across multiple poll cycles. The old implementation failed with zero calls. The complete uploader suite passed after the change, with 15 tests and 244 assertions. The suite uses temporary directories for fake cache fixtures and does not run Cargo. Its scratch directory now follows `SEMIO_TEST_ARTIFACT_DIR` or the platform temporary directory without imposing the unrelated Cargo workspace isolation prerequisite. The verification placed scratch under the ticket’s generated directory.

The existing uploader remained live on the prior sealed source. Its verified spool was active, so its process and files were left alone. Current capacity and Process3D startup still depend on the running jobs and actual host admission.

The later live check still found PID 28414 on the older implementation with {'queued': 469, 'deferred': 3, 'due': 466, 'heldClaim': 4}. Source inspection confirmed that the uploader takeover identity includes the endpoint, operator generation and credential fingerprint. Adding an implementation fingerprint directly to each producer would let concurrent sealed builds on different versions alternate ownership. A deployment handoff needs monotonic supervisor custody. No runtime identity, lease or spool was changed.

A later direct macOS VM sample of the same live PID measured a current physical footprint of 228.9 MB and a 2.3 GB lifetime peak. Several earlier observations reported high footprint, but this sample does not support reclaiming the previous 1.9 GB by restarting the worker. Its process and durable spool remained in place.

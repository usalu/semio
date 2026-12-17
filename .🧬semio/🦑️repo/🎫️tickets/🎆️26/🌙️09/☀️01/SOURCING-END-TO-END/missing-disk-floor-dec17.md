# Missing Repository Disk Floor

The requested `📦️budget/🛡️floor/🟦️.ts` is absent in live source and both held ddb and c121 cuts. A bounded repo-library search found no other definitions of its four requested functions. Unit-cache launch imports `repositoryDiskFullV1` and `withEnospcReliefV1`; lane pool imports `sampleRepositoryHostFloorV1`; unit-cache GC and remote-cache sizing import `repositoryHostFloorBytesV1`.

The retry caller restricts relief to retryable ENOSPC or recognized GC out-of-space errors, runs the existing single-flight collector, passes `needBytes: 1`, and requires unrelated and exhausted failures to propagate. The pool consumes a host sample with free and floor bytes and uses it to trigger idle lane eviction; the GC computes the positive deficit against the floor and treats an unmeasured infinite free value as no required target. These call sites do not specify a complete retry or concurrency protocol.

Native image shards expose a separately authored `nativeImageHostFloorBytesV1`, with a policy of 17.5% bounded by 16 and 64 GiB. It is an image-shard rule and has not been established as the missing repository-wide floor. No direct equivalent or safe policy substitution was proven. The inspection used direct Node filesystem reads explicitly authorized during the repo-door outage; no commands or product writes were performed.

## Verified Runtime Policy

The first host sample reached an independent shared policy defect. Both the authored data and closed schema lacked the image, sparse floor and host emergency definitions that their consumers still required. The held cuts agreed on all prior definitions, and the repair retained the live failure timeout. The checkout overlay now resolves through its own path authority. The plain CAS backend requires no old sparse-image entry.

The native host sample reported 25,548,259,328 bytes free against the hard floor of 14,495,514,624 bytes in run `20261216T233136828Z-81826-j3hy1m`. The neutral SQLite retry cases and two independent host-watermark arithmetic cases passed in `20261216T233217806Z-82230-lgithm`.

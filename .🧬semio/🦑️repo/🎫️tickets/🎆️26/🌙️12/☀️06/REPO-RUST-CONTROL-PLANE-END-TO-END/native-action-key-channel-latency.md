# Native Action Key Channel

The signed follow-on frontend passed the issued native action-key worker suite `20261216T110737119Z-18656-u4qj77`. The two tests checked the shared retained vectors, independent Ajv validation, cancellation, concurrent requests, request limits and the worker’s terminal drain. The run recorded the actual native channel marker.

The local benchmark used the same authenticated frontend, the ordinary issued channel, and the same action inputs for both computations `20261216T110822489Z-19586-z05y84`. Every key matched. The first native request, including worker startup, took 24.331 ms.

| File rows | In-process TypeScript median | Owned Rust channel median |
| --- | ---: | ---: |
| 256 | 0.206 ms | 0.529 ms |
| 8,192 | 5.925 ms | 9.676 ms |

Each row uses nine alternating pairs. The channel measurement includes request serialization, validation, transport and response parsing. The TypeScript measurement includes its canonicalization and hashing. Both measurements exclude reading source files and deriving their digests.

Current policy selects the Rust channel with `SEMIO_ADMITTED_ACTION_KEYS=1`. Its deterministic core is exercised in the signed binary. Moving the scheduler and key derivation into the same Rust process removes this per-request channel cost and provides a direct performance comparison against the current scheduler.

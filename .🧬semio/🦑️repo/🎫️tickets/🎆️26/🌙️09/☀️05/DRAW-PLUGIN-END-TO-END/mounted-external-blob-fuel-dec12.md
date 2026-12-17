# Mounted External Blob Fuel Probe — December 12

A generated-only variant of the existing passing control changed only turn fuel to an environment input, increased lifetime stock to 2^40 and bounded the worker loop at 5,000 turns. The cancellation fixture remained unchanged at 65,536 fuel. The native graph was built under a 2,048 MB reservation; lower-fuel tests reused the identical binary under a 768 MB runtime reservation. The staged/local/cached graph remains hybrid, and actor replies were supplied by the fixture.

| Per-turn fuel | Observed result |
| --- | --- |
| 4,096 | After 5,000 turns, no hydration session, no plan, no load, no cache or lane; lifetime fuel remained 1,099,501,595,658. Cancellation close failed to finish in 1,000 turns. |
| 8,192 | Hydration phase 3, before a plan was observed; original child receipt exceeded the remaining retained grant. Close then failed with original return source CPU exceeding spent and held authority. |
| 10,240 | Root plan emitted and acknowledged; hydration phase 3 then hit the same child receipt invariant. Close failed with the same source CPU error. |
| 12,288 | Root and complete plans emitted and acknowledged, matching BlobLoad replied; hydration phase 7 (snapshot scope close) hit the same child receipt invariant. Close failed with the same source CPU error. |
| 16,384 | Full external effect control passed: root, complete, page, close, cache, image and lane, worker/decoder/original retirement and late exact reply rejection. Unchanged pending-page cancellation and reservation cancellation controls also passed. |

The useful tested bracket for this fixture is above 12,288 and at most 16,384, not a proven monotonic or exact minimum. The 4,096 boundary is before hydration is installed while the decoder-equipped caller services original turns, so it is distinct from the earlier inline mounted artboard stall; this observation does not isolate a decoder cost or establish causation. The 8,192–12,288 failures are concrete receipt and closure errors in this hybrid fixture and are not established product defects. The failed runs cannot prove correct retirement. An initial binary invocation selected zero tests, and another lacked the manifest path; neither was counted.

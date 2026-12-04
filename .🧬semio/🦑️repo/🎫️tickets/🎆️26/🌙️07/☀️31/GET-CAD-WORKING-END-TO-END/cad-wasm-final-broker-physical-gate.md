# CAD Wasm Final Broker Physical Gate

At 16:11:15 UTC the first-party unit wait record for broker PID 27586 reported `semio_hub_cad_component`, one waiting and none running, predicted 6,144 MiB, grant 7,319 MiB, foreign 969 MiB, budget 260 MiB and reason `idle`. The parent residual is approximately 6,350 MiB. The budget is the broker’s soft-share calculation, not by itself proof of a 260 MiB parent limit.

The host-capacity grant directory contained the CAD orchestration reservation of 1,616 MiB for PID 73574 and five `unit-growth` rows for PID 27586: 4,528, 981, 179, 11 and 4 MiB. They total 7,319 MiB, exactly the reported grant. Both owners were live and their `ps` start times matched the ledger birth timestamps to the second. Other sampled grants were attached to live PIDs, including Stdio 1,536 MiB, dependencies 2,701 MiB and two separate gc commands at 620 MiB each; a PID liveness check alone does not establish all birth identities or prove any one reservation reclaimable. No obsolete or same-owner circular reservation was demonstrated.

The host capacity sample at 16:10:45 UTC recorded 4,885 MiB available on a 16,384 MiB host; the warden sample at 16:11:21 recorded 4,798 MiB available, calm, swap-out zero. Both are below the unit’s 6,144 MiB prediction even before a margin. Current source lets an idle unit exceed the soft budget within the parent residual, but a strict primary Wasm cdylib final additionally requires measured physical room and does not use a forced idle escape. Current policy states a 15% total-memory margin, approximately 2,458 MiB on this host; under that current policy the 4,798 MiB sample is roughly 3,804 MiB short of the prediction plus margin. The samples are not simultaneous and the broker’s captured implementation and exact instantaneous physical decision were not authenticated; the wait row says `idle`, not a typed physical refusal. The physical shortfall is independently measured, not a proven sole cause of the queue state.

The only established safe path is to let existing owners and the warden continue until genuine room appears or the existing broker produces a bounded refusal; no grant deletion, floor change, restart or duplicate was attempted. The queue is not a successful Wasm receipt.

## Physical admission timeout retains the actual cause

A stricter Wasm final can exhaust measured physical headroom after the broker has already obtained enough combined parent and supplementary memory. At expiry the broker was releasing that supplementary grant before classifying the refusal. The post-release parent residual could then hide the original physical hold.

The broker now classifies from the still-owned reservation and current physical-room read, then gives the grant back and returns the typed verdict. It preserves strict admission, queue expiry and grant retirement. The regression supplied a 512 MiB base grant, 500 MiB overhead, and a 244 MiB supplementary grant for a 256 MiB final unit. It reproduced a false parent-memory refusal before the change. The schema-backed test and independent SQLite check now require physical-memory refusal, zero admissions, the exact supplement and one release. Deadline and growth suites passed 21 tests with 150 assertions.

The held CAD run uses previously loaded code. This correction does not change that process or its memory policy. Its actual broker log independently records the physical hold.


The live broker PID 27586 and Cargo PID 54410 both had the exact held source root as working directory. Its admission file digest is d92f5f7b542ab759bd0958dab68a6948e91e274dbe40bf0b82fa6a52ea31d25e. That file still gives back growth before classifying expiry, and its policy declares 2,700,000 ms maximum wait for a queued unit. The live broker reported 2,501 seconds queued at inspection. The installed owner therefore remains a valid observation of the old behavior only.

The observed queue then expired at 2,701 seconds. The frozen unit-cache wrapper logged grant refusal and round two, and its 20-second fleet offer went unclaimed. The original scheduler child retired while Cargo and the exact wrapper stayed alive. No component or outer Cargo terminal was emitted at the sample. This establishes the concrete retry behavior of the older running source.

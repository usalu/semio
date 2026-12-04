# Fleet Requeue Delay During Release Compilation

The exact production release at source `9cd15e7dfb03` and compiler lane `qee3a7f` took 743.222 seconds. The client assigned each of two critical-path Rust units to the fleet three times. Each sequence returned to the scheduler queue after its third placement, expired in the requeue phase and then completed on the original local compiler grant.

| Cargo unit | Fleet time before local fallback | Recorded local cost | Recorded local compiler peak |
| --- | ---: | ---: | ---: |
| CLI library | 89.559 s | 33.862 s | 1,368 MiB |
| Final repository executable | 163.580 s | 121.147 s | 1,370 MiB |

The fleet time comes from each unit's own offload event. The local costs are the broker's learned cost values after that run. Each peak comes from the current unit's recorded profile. Compilation ultimately restored 352 exact compiler outputs and compiled 32 units under its original managed ownership.

The REAPI client starts a one-time execution deadline at the first executing transition and a 20-second requeue timer on each executing-to-queued transition. A replacement assignment returns to the executing phase. Three consecutive attempts can therefore consume appreciably more wall time than one queue timer. The published status exposed 941 refused and 945 retried actions over the scheduler's lifetime, with a 10.1-second p90 and a 126.5-second maximum over its last 512 placed queue samples. It exposes aggregate counters. The requester-side ledgers identify each observed compiler requeue; authentic per-attempt worker reasons were unavailable in that status.

## Reproduced reconnect deadline

An independent loopback HTTP/2 replay submitted one operation and attached once to its existing name. The within-budget control completed in 242 ms. A second operation remained queued across an interrupted stream. Its authored 400 ms requeue budget should expire before the next answer, but reopening the stream established a fresh timer and accepted the result at 517 ms. The two traces use the same production REAPI client and distinct neutral input scenarios. [Replay](probe-fleet-requeue-deadline.ts) · [Neutral input](fleet-requeue-deadline.json)

The internal client currently calls its phase timer setup again after a transport loss. The absolute execution deadline survives. The active queue timer does not survive reattachment. The source correction needs to preserve an existing continuous queue deadline at that boundary, while a genuine executing transition continues to use the original action deadline.

## Next managed invocation

The authored `SEMIO_OFFLOAD=never` mode selects local compiler execution while keeping the normal host, Warden and artifact custody. The native unit cache's compiler-output lookup and publication remain separate from this execution decision. The next controlled release uses this mode if the fleet remains unhealthy. Its exact elapsed time and retained-output use can independently confirm the effect under its own source and host conditions.


## Corrected reconnect behavior

The production REAPI client keeps the original timer armed during transport reconnection and retry delay while the current phase is queue or requeue. A fresh assignment still transitions through the existing execution deadline. An interrupted or expired transport returns through the existing cancellation or timeout classification without submitting a duplicate operation.

The maintained neutral corpus covers four cases with a 400 ms queue allowance. An independent Python reference calculates the intended outcome from the scripted phase transitions. Before the fix, the two continuous queue expirations incorrectly succeeded around 517 ms. The real HTTP/2 gRPC test now expires initial queue at 403.29 ms and requeue at 403.26 ms. A genuine fresh assignment attached before the deadline and published a result at 519.38 ms. Each case submitted one Execute and attached once to its original operation. The complete timeout suite passed 25 tests and 93 assertions. The independent physical replay returned the expected success at 243 ms and timeout at 403 ms, each with one submission and one resume.

This is a live source correction made after release source `20fd458c9685` was sealed. These loopback results are separate from that release's production qualification. Distinct executing assignments retain their existing placement and execution deadlines.

The TypeScript compiler passed with the REAPI client and its maintained timeout suite as the focused entry files.


The managed macOS build from `20fd458c9685` selected local execution under the authored offload mode and retained both compiler cache lookups and publication. Its compiler lane recorded zero fleet execution offers, 360 exact outputs restored and 24 compilations. The sole command exited successfully after 509.381 seconds, with a different source cut and reuse count than the 743.222-second build. [Managed release evidence](native-vitest-control-plane-release.md)

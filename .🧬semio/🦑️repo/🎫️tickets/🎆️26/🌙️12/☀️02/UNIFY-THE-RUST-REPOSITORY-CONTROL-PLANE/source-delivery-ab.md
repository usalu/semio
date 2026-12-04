# Source Delivery A/B

The maintained captured-byte fallback produced the same snapshot as the native materializer in all six observations, and was faster on this warm physical fixture, at substantially higher reported peak memory. This is a source-construction comparison, not a public command or child-loader benchmark.

The retained `measure-source-delivery.ts` invokes the actual `privateRepositoryInvocationV1` for the private fixture and creates its issued resource control. Both modes capture the same runtime entry under that Original from `/Volumes/semio-input-proof/n/r/cr.HrYsX`; code is loaded from the independent physical stage `/Volumes/semio-input-proof/n/rp-urRNpLhb`. The native mode calls `captureCompilerBuildSourceInventoryV1` followed by the maintained `withNativeSourceSnapshotV1` with optimized 824e executable `dca131cec587b7cebeeb62b56d726a3ea4c14b9fdf0a3a8900035a31202f2af2` and rereads and hashes the snapshot within its callback. The fallback calls `captureCompilerBuildSourceClosureV1` and `buildSourceClosureTextV1`. In each case the source capture retains its real memo and content validation, and the invocation checks and native temporary-file retirement remain active. This does not execute the command child or exercise the loader's final verification. The physical stage only held a temporary probe copy, now removed.

| Mode, alternating order | Capture ms | Delivery and verification ms | `/usr/bin/time -l` peak RSS |
| --- | ---: | ---: | ---: |
| Native 1 | 451.3 | 586.2 | 259,457,024 bytes |
| Fallback 1 | 529.8 | 8.2 | 621,936,640 bytes |
| Native 2 | 105.0 | 391.6 | 274,268,160 bytes |
| Fallback 2 | 229.5 | 7.3 | 618,496,000 bytes |
| Native 3 | 97.3 | 356.6 | 268,730,368 bytes |
| Fallback 3 | 264.8 | 8.9 | 637,124,608 bytes |

Every result covered 3,025 files and produced 46,580,905 bytes, with matching computed and receipt SHA-256 `ca57cc53467020abd578bb51257cfb912cf92635ea9c0a4c4df01a01de5ce5b5`. Matching hashes establish the practical parity checked here; this is not a byte-by-byte retained comparison. Median capture plus delivery was about 496.6 ms native and 273.7 ms fallback. Capture is not the same subphase: fallback capture already base64 encodes and validates/serializes the closure, whereas native capture produces an inventory. Native delivery includes a file reread and SHA-256 in the callback; fallback's separately computed confirmation digest occurs after the indicated delivery timer. RSS is the `time` command's reported maximum for each invocation, not a sampled total of simultaneous parent and child processes; native's separate worker can add memory. First runs include warming and there are only three observations per path on one macOS host. No performance guarantee follows.

The significant memory difference argues against switching unconditionally on latency alone. A next qualification should run actual affected commands and child loader in both modes, measure process-tree concurrent peak, verify outputs and cancellation with source mutation and stale or changed authority, and define an explicit memory reservation before choosing the path. Fresh source admission and its absence, membership, package and import checks must remain, with the Original/control and the loader proof unchanged. A persistent cache additionally needs the authentication and stale-writer fencing described in `source-materialization-readmission-audit.md`.

# Fleet Output Local Latency

The ticket harness `bench-fleet-output-latency.mjs` alternated the maintained TypeScript follower and an actual `--native-fleet-output-stream` process from frozen `8e852f948181fd76502cdfe26063508647ec1491c9e7df373383a7bc34423302` on this macOS host. Each route consumed the same ordered 32 chunks of 17 UTF-8 bytes with identical nonce, offsets, origin and terminal bit, with two warmup rounds and 24 measured rounds. All emitted text and the retained offset were checked. Each steady sample is an individual sequential send-to-visible response after the first chunk.

| Measured latency | Retained p50 / p95 | Actor p50 / p95 |
| --- | ---: | ---: |
| First visible, 24 samples | 0.110 / 0.179 ms | 5.357 / 7.144 ms |
| Subsequent chunk, 744 samples | 0.0324 / 0.0772 ms | 0.0298 / 0.0750 ms |

The actor first includes a fresh process spawn and its ready handshake; the retained first starts inside an already warm Bun process and therefore excludes Bun startup. Actor steady samples include JSON stdin/stdout round trips; the retained follower reads in-memory encoded ActionResult protobuf frames. This intentionally measures these local owner boundaries, not like-for-like end-to-end remote execution, HTTP transfer, CAS polling, real output delivery, the not-yet-integrated public bridge, or overall time saved. The similar steady figures and actor startup cost do not establish an end-to-end speedup. Percentiles use nearest-rank selection, no outlier filtering. The run held a 768 MB Repo capacity grant.

Run via `repo --lang=en capacity run --memory=768 -- repo --lang=en tools exec --light bun -- <ticket>/bench-fleet-output-latency.mjs <ticket>/🗑️generated/cs/fleet-domain-8e852f948181/repo`.

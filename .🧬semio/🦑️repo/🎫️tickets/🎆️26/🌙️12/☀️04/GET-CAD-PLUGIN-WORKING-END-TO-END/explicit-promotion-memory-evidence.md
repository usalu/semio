# Explicit Promotion Memory Evidence

Read-only inspection of the four retained runs and the host ledger; no managed run or live process was started. All run metadata calls the command `repo test-file` and records success. Their output is the explicit tooling-promotion path; the environment setting itself is not recorded in run.json. The initial admission is the root host-capacity request labelled `tooling publication`: operation `command`, priority `batch`, one CPU/job, fixed 2,048 MiB, mandatory admission and retained reservation. It is not the eventual test-file workload class. The live policy's `promotion.verify.stageMegabytes` is 2,048; inherited reservations are verified/upgraded.

| Run (UTC) | Total duration | Logged capacity wait | Other observed facts |
| --- | ---: | ---: | --- |
| 05:10:01 / 94319 | 43.330 s | 8 s | Admission 9,068 MiB available; nine kernels plus door reported staged/promoted |
| 05:23:26 / 9325 | 110.939 s | 40 s | Admission 8,200 MiB available; nine kernels plus door |
| 05:36:14 / 25004 | 131.191 s | 121 s | Only the door reported promoted; log says admission after the cores-busy wait, without the normal admission availability line |
| 05:43:17 / 34757 | 113.192 s | 62 s | Admission 8,974 MiB available; nine kernels plus door |

Logged wait seconds are rounded and the subtraction from total is not an exact phase measurement. None of these logs records an attributable promotion process-tree peak. The Warden alarm journal has no entries during the four windows and no entries for the four run PIDs; the last retained alarm predates them. This is not evidence that no peak occurred. Grant .stats files are live-only and the gate deletes them at release; the retained estimates.json has no tooling-publication class sample in these windows. The launcher PID in run.json is not itself proof of the capture child PID or its birth identity.

The retained 10-second metrics tier supplies only machine aggregates, not a promotion identity. Rows straddling a run boundary cover up to 10 seconds outside the run; their per-bucket extrema are from the collector's observations. Approximate MiB extrema during those overlapping buckets were:

| Run | Host available, min–max | Warden subjects memory, min–max | Warden subject count, min–max |
| --- | ---: | ---: | ---: |
| 94319 | 7,204–8,834 | 523–1,219 | 6–10 |
| 9325 | 6,955–8,332 | 755–2,553 | 6–12 |
| 25004 | 6,994–9,448 | 732–2,165 | 5–12 |
| 34757 | 6,991–9,096 | 446–1,538 | 5–10 |

The collector derives both process.repo.memory and warden.subjects.memory from the same aggregate Warden subjects total. It does not expose a per-PID promotion peak, and the subject total is not all host memory. The observed gate queue lines also report concurrent 4,096 MiB ensure grants and 1,024–1,190 MiB MCP grants. These overlapping, sampled aggregates cannot determine the promotion's own peak or safely justify lowering 2,048 MiB.

The current explicit path stages serially under one retained 2,048 MiB grant, sharing a generation session across door and kernels and clearing it before release. It compacts staged results, releases before candidate tests, and separately admits post-test repairs. A one-door-only run is shorter, but these records do not show whether its peak is smaller. Splitting a full group into independently admitted releases would also change the shared-generation coherence contract; only a measured, authenticated generation/custody design could justify it.

For a later controlled measurement, retain the exact grant ID, holder PID plus birth/boot identity, process-tree observation scope and each grant .stats peak/count before its owner releases the reservation; preserve a bounded final record with phase and run ID. Capture enough samples during full 10-entry and door-only stages, including fallback/validation paths and candidate subprocesses, and account for sampling gaps and other grants. Compare multiple cold and warm runs before changing the declared floor; a single aggregate host maximum or one fast run is not a workload peak.

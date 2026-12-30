# Scheduler and capacity audit

At 2026-12-27 10:04 UTC the five scheduler jobs owned by thread 01a2b368-d782-7883-b9eb-ae2f25d6012c were not orphaned records. Each exact run receipt was still marked running, its supervisor and nested repo cargo wrapper responded to a process-existence check, and its output log was actively reporting capacity waits at 10:04:30–36 UTC. Earlier captured repo process-tree receipts establish the parent chains for PIDs 4509 and 6626; the capacity ledger independently records their matching process start times and current waiting requests.

| Scheduler job | Exact local run receipt | Supervisor PID | Cargo wrapper PID |
| --- | --- | ---: | ---: |
| ae15791f-76c6-4274-8d28-a844a167bf70 | 20261226T235000480Z-99297-sjfg2r | 99297 | 4509 |
| a3cabb3e-5a1c-482f-9c55-908551bb7f0c | 20261226T235046859Z-2311-z312dx | 2311 | 6626 |
| b6a7b1db-1938-428c-9aa3-2474656c50fa | 20261227T035647353Z-80643-v24qcj | 80643 | 83015 |
| 913b6069-9e38-4958-9b3c-e189df59994d | 20261227T043232433Z-74377-ieroc3 | 74377 | 95912 |
| 8f5a4706-ffa9-489f-9b7b-bb108f1e9436 | 20261227T044226626Z-90351-2lv95f | 90351 | 10661 |

The scheduler counts each as running with a 1536 MB scheduler reservation. This is separate from the machine capacity ledger: the nested cargo wrappers are waiting for capacity and hold no cargo capacity grant. In the sampled state, the host had 30 capacity waiters and the warden was in guard/hold under memory pressure. Their logs report repeated ledger waits and requests ahead of them, including waits past the configured 300-second threshold. No evidence here establishes that a Rust compiler or test binary is actively making progress.

The scheduler offers the repo-owned operation repo scheduler cancel with the exact ticket, which stops a running command or removes a queued job; each of these jobs had one ticket in the sampled scheduler view. Because the processes are live and this audit was read-only, no cancellation, force release, prioritization, or duplicate job was attempted. If a test is intentionally abandoned, cancellation by its exact ticket is the managed remedy; removing a live capacity request or reservation directly would be unsafe. Resolving host pressure and the scheduler holding its reservation while its nested job awaits another admission needs a repository scheduler/capacity design fix.

Supporting receipt snapshots: 20261227T025906835Z-36118-t2ilc3 and 20261227T025920125Z-36655-bl8jax for PID 4509; 20261227T091148258Z-13486-7z43i4 for PID 6626; 20261227T091708368Z-31121-47h8sy for later parent processes. These are local repo run receipts, not artifacts added to the ticket.

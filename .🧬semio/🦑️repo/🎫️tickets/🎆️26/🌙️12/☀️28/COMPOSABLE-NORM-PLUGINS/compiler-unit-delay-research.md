# Compiler-unit delay investigation

The held release lane pa36b4 showed repeated slow cycles, but lookup records are emitted after compilation and do not measure RPC latency. Per-lane events in .cache/b/r/m/u/x/pa36b4.jsonl show remote miss and claim times of tens or hundreds of milliseconds for the affected units. The corresponding .cache/b/r/m/u/x/offload.jsonl records identify remote execution queue timeouts before local fallback:

| Unit | Offload total | Execute phase | Outcome |
| --- | ---: | ---: | --- |
| replication_ids | 63,939 ms | 62,198 ms | queue-timeout |
| replication_interaction | 64,569 ms | 61,842 ms | queue-timeout |
| value_paged_clone | 63,498 ms | 60,664 ms | queue-timeout |
| replication_causal | 68,932 ms | 65,586 ms | queue-timeout |

These observations explain the approximately one-minute portion of those cycles, not why workers did not claim them or whether the queue budget is inappropriate. Slot waits and local compile add time. One adjacent unit was successfully offloaded, so the evidence does not establish a general remote execution outage. The release continued making progress. No source was changed and no load-generating probes were run.

A candidate regression, conditional on proving a scheduling or fallback defect, would use injected worker and clock ports with a queued remote execution and an available local slot. Assert the chosen policy respects its bounded fallback, cancels or relinquishes the remote operation, reports phase timing, and does not compile twice. Include an independent language-agnostic fixture and oracle for the selected policy. The present observations alone do not justify selecting a new bound or changing scheduling behavior.

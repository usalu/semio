# Fleet Action Budget

The five-sample public latency baseline measured a 1,962 ms median fleet action and 2,109 ms median wall time. During a separate high-contention probe, the profile recorded 4,812 ms for backlog lag and 4,462 ms for the native journal activity. Workers and rates reached the five-second reader deadline. Local leases, scheduler and capacity completed in 52 ms, 105 ms and 160 ms in that sample. Worker tree observations shared the same saturated source storage.

The live store held 35 recent journal segments totalling 31.87 MB. The native reader now skips allocating parsed JSON for lines that cannot hold a relevant output suffix and keeps the full decode for escaped strings. The independent language-neutral process fixture checks every emitted observation and the completion frame on 16 publishers and 102,400 ordinary source events. Eight alternating warm comparisons measured 222.99 ms before and 86.21 ms after for the native reader. The live backlog path keeps the already observed journal head while it reads that head's bounded tail, and the attestation reader uses the existing bounded origin parallelism. Fleet view observations overlap the independently authored head, attestation, retirement and view reads. Journal gap reading receives its caller's cancellation signal.

The fleet action still depends on shared storage and has no proven one-second full-report bound. The previous five-second deadlines and partial-report semantics remain in force. The next dashboard slice reduces human first-paint time by replaying the recent locally held observation and continuing to show its age during live refresh.

Five focused fleet regressions passed, including output paths with escaped punctuation and uppercase extensions. A broader combined Bun test was interrupted by the host memory warden.

[Independent native journal harness](measure-fleet-journal.py)

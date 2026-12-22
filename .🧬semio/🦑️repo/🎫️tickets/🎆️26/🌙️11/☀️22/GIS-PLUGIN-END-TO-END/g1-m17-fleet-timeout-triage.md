# g1-m17 Fleet Timeout Triage

Run 20261220T171611564Z-59657-645a1w selected promoted snapshot 18de8cc31eef during promotion, requested g1-m17 with 1280 MB, and ended after 10.217 seconds with `declined (refused; execution: queue-timeout)`. The complete local run output contains no worker exception or timing of worker admission. The fleet-run text describes queue-timeout as no worker taking the action within the wait.

A subsequent `repo fleet status --section=workers` at about 17:17 UTC reports g1-m17 ready with no memory reading and first error `undefined is not an object (evaluating policy.labels[language])`, reference 7e8386ce. The status offers no error timestamp or association to the declined run. Searches of current tracked framework production source found no executable occurrence of that exact expression; it appears in process progress tests, while current production uses other label expressions. Worker or prior promoted source may differ; no evidence here establishes a causal link, nor a reproducible current live source defect. No source was changed, no remote work submitted, and no machine was contacted outside repo tools.

## Direct fleet operation timeout contract

The fleet CLI reports `execution:` from the remote-operation phase. Its client calls `executeOffloadV1` without connect or initial queue overrides. That client converts expiry in its `connect`, `queue`, or `requeue` phase to `queue-timeout`; its underlying detail names the phase, but the CLI prints only the coarse execution phase and reason. The schema base connect and queue waits are 3 and 8 seconds, load-scaled with 30-second ceilings; remote operation requeue wait is 240 seconds. Therefore the captured reason does not prove which client timer expired and is not itself a worker-local memory timer or readiness-age result. The public `--seconds` option sets the action execution budget and does not change those opening waits. The supported internal checkout-test queue control is not exposed by the direct fleet command.

The later run 20261220T171952916Z-74558-w533pl reports queue-timeout for g1-m18 and g1-m11; g1-m17 was explicitly rejected for 844 MB available versus 1280 MB requested, and g1-m03 was absent. No timeout or resource-policy changes were made.

## CLI timer detail

The fleet refusal formatter now includes the existing `connect`, `queue`, or `requeue` timer detail for a queue-timeout, with values constrained by the remote-operation schema. Other text stays private, and admission and timer budgets are unchanged. The real CLI fixture uses neutral cases and an independent SQLite oracle in both languages; it failed before the patch (run 20261220T172258279Z-91583-nhao1q) and passed afterward (20261220T172320286Z-93966-zq57iw, 58 assertions).

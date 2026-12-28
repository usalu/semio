# Graph-plan capacity owner

The 4,626 MB graph-plan reservation belongs to PID 33417, the current launchd-owned repository graph host, with child slice worker PID 82684. `repo service host status --json` reported two clients and one in-flight plan; it identified the worker as scanning the source-owner inventory. The reported completed-owner count increased from 716 to 717 between receipts `20261227T032206570Z-16555-1mxskf` and `20261227T032219207Z-17037-jr6kmf`. Lease status also marked its graph image, facts shard and graph state as progressing. Capacity listed no idle grants; observed graph-plan memory was 2,703 MB at the sample.

The operation is slow but demonstrates forward progress. It is not a verified stale or idle reservation, and stopping its host would affect active clients. No owner, process or grant was changed.

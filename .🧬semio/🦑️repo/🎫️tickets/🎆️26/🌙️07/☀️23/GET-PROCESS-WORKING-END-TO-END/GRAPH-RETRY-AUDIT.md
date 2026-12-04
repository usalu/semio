# Graph Worker Retry Audit

The Process package log repeats a restart decision alongside changing graph progress. Those repeated lines alone do not prove repeated worker deaths: the same decision remains visible as subsequent progress is rendered. The displayed `0 s` is the rounded first 250 ms restart backoff; the next backoffs are 1, 4, 12 and 30 seconds.

The graph slice pool classifies externally signalled workers as `slice-killed`. Under pressure it first cuts the graph level and immediately readmits; after available cuts, it awaits host calm and uses the restart backoff. A worker lasting at least 60 seconds resets the replica-churn window; retry count is independently bounded at 120, and short restarts are bounded by 900 seconds. The resident cut-stops tests cover an external SIGKILL and a kill at the last cut level.

The supplied log does not establish a tight retry loop, the host pressure at the death, or a failing retry policy. No real job was retried and no code was changed. A diagnosis of actual pressure would need distinct slice-exit events and their timestamps, worker peaks and contemporaneous host capacity/pressure observations.

## Subsequent Process package progress

The same managed package run later reported publishing the sealed project graph to the fleet. This shows that the observed resource-transient worker retries did eventually leave graph discovery for this run. Package test execution and its terminal verdict are still separate evidence.

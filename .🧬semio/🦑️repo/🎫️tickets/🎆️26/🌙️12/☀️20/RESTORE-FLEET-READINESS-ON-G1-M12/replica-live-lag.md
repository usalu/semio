# Live Replica Lag

After the earlier convergence record, `repo fleet why-not-ready g1-m12` reported `replica-catching-up`; the worker view reported 98 fleet events remaining. A subsequent `repo replica status --json` showed 27 events behind across current origins. These are changing per-origin journal counters, distinct from the raw incoming queue that includes virtual index entries. The old convergence record does not establish that the current event stream is caught up.

The dry-run fleet collection request `11aea1380e95` was still awaiting the worker's response when last polled; no cleanup result was returned.

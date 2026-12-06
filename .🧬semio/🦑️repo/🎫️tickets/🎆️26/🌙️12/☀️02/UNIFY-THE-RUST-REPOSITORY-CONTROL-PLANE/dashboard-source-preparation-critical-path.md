# Dashboard task source preparation

The 623-input release ran the selected Go package from a real keyboard-launched dashboard task. The daemon recorded exit 0. Elapsed time between its starting and terminal events was 450.71 seconds. The Go package’s own test-file receipt reported 7.72 seconds running and 105 ms queued. This was a completed task, so the attempt provides no evidence of cancellation while queued. The fixture now detects this terminal outcome immediately and saves the task log instead of waiting for a keyboard condition that can never occur.

The log names two independent costs. First the edit-health wait spent 120 seconds on broken TypeScript test files. The Go executor actually runs the entire package, so relaxing that check requires a declared package/fixture and orchestrator dependency scope. Then cold acquisition of the task’s snapshot and lane took 304.53 seconds for 184,621 entries, including a whole clone into the previously unpinned lane. The final validation confirmed that the task's observed source was unchanged. Those numbers belong to one real run under host contention.

The retained execution manifest was 45,801,362 bytes. Each of the base and lane manifests was 53,026,514 bytes. The base and lane pins agree on generation 1 and the receipt marks its capture consistent. The durable manifests cover a complete repository checkout. Shrinking the read set requires a justified source contract or enforcing an immutable filesystem view that supplies absent files on demand. A selective queue or retention change needs to prove that the command still sees the same source, relative files, imports and fixtures.

[Terminal event](🗑️generated/routes/dashboard-tracked-3fb83682cc83/en-94dmiup8/positive-terminal-event.json) · [Task log](🗑️generated/routes/dashboard-tracked-3fb83682cc83/en-94dmiup8/positive-task-log.txt)

## Verified queued cancellation

A second keyboard journey launched an explicit 7,168 MiB capacity request for the registered version command. The real scheduler measured 2,174 MiB spare, queued the task and printed its wait state. The PTY observed that line, issued the dashboard stop command and recorded exit 130. The command body was never admitted. The journey took 2.23 seconds. This test independently exercises the queue behavior that the earlier Go task did not encounter.

[Keyboard and daemon evidence](🗑️generated/routes/dashboard-tracked-3fb83682cc83/en-b28l2wz3/queued-cancellation-result.json) · [Warm source verification](native-lane-materialization.md)

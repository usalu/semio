# Staged extension build batching

The proposed patch is `🗑️generated/b/extension-batch.patch`. It leaves Process on its standalone admission and, for the matching isolated all-component run and compatible overrides, runs Robotic, Wood, Concrete and Metal serially under one 2,560 MB, one-CPU retained grant. Each inherited build rechecks the live grant before every attempt. The extension mode requires the exact source tag and isolated run, one authenticated job and CPU, and `SEMIO_BUILD_PARALLEL=1`; Process and unknown components are refused. Larger memory or CPU overrides retain standalone admissions. An atomic phase marker preserves the active component in the failure or cancellation status, and explicit signal traps let the parent record its cancellation.

The separate proposed durable test patch is `🗑️generated/b/extension-batch-test.patch`, adding one `test-extension-batch.py` under the ticket. Its default mode copies the live scripts only into a fresh temporary generated directory; it has no dependency on the staging directory. Its optional `--source-dir` accepts the staged copies for review. It includes fake admissions and Cargo, per-component mock locked graphs, receipts, stamps and logs; one-admission sequencing, failure and cancellation; scheduler-loss retry under both grouped and standalone paths; a lost grant before retry; invalid source/mode/component; higher memory and CPU fallback; stale markers; and one-job binding. Its grant tests exercise adversarial values and a real isolated test ledger, including a lent grant, without reserving host capacity. The fake graph/stamp evidence does not establish a real compile or dependency proof.

The test passed against the staged scripts and initially failed against the unchanged live scripts as expected. The three live scripts were subsequently updated concurrently and now match the staged versions; the test also passed against those live scripts using fresh temporary generated copies. The fake process wrappers use a quoted POSIX shell and were exercised with interpreter and script paths containing spaces. POSIX process-group cancellation was exercised; native Windows launch and cancellation were not exercised here. All staged file paths are below 256 characters. This staging task did not itself edit the live scripts, alter the active V11 shell or start a heavy job.

For independent review run:

```sh
repo tools exec --light python -- -B '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END/🗑️generated/b/test-extension-batch.py' --source-dir '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END/🗑️generated/b'
```

After the patches are reviewed and integrated, run the proposed ticket test without `--source-dir`; it defaults to the live scripts. A real admitted build remains necessary to verify the complete fleet, source-custody and compiler behavior.

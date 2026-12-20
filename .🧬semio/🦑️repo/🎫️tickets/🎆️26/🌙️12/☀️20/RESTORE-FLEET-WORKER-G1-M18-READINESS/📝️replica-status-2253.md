# Replica Status at 22:53 UTC

`repo replica status --json` completed against native daemon PID 36025 with sync enabled and store reachable. It reported shared-source trust `verifiedMs` 2026-12-20 21:57:53.829 UTC, a change from the earlier null status. Its convergence record at 22:50:19.919 UTC said `converged`, with no remedy items. The source of that record describes non-file fleet-field remedies, not a byte-for-byte shared-tree comparison, so it is not proof of full convergence.

The same live status reported 831 incoming entries, 2,497 lost-area files and four origins with nonzero behind events (1, 2, 12 and 4 respectively). These are live counters and may change during the read; they do not prove loss, permanence or eventual success. The earlier point-in-time queue count was 815; the increase precludes claiming that the queue has drained. The separate full verifier has not produced a trustworthy result. No rebaseline, forced apply, or acknowledgement was run.

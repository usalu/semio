# Working absences and preserved staged bytes

A second bounded Git status found 2,042 absent paths. Each was an unstaged working deletion. The selected earlier visible-file archives contained no matching regular file copy for these names. Every one of the 2,042 names retained a stage-zero entry in the exact private copy of the current Git index. The index checksum and its external SHA-256 matched. The seven private pack indexes were checked against their custody receipts and supplied the complete set of 2,042 staged Git objects.

Git independently opened each object using only the two private pack directories, with lazy fetch and object replacements disabled. Streaming readback verified all 2,042 complete blob envelopes against their staged Git object names and recorded SHA-256 per blob. In total, 38,870,058 content bytes were verified. This covers the staged file bytes for the observed working deletions. The absence observations remain per path, and the 2,042 live paths were left absent. Two large individual pack files still await full physical readback, which is separate from the complete blob readback for these paths.

| Check | Run | Evidence SHA-256 |
|---|---|---|
| Git status and absence classification | `20261227T124042148Z-21136-wi8opw` | `8386b5211e2b687365d50a4982f00446bc032e53752339ed9207dd5be28f713c` |
| Private index and pack-index coverage | `20261227T124221767Z-25975-1q6s7c` | `4b96fb01efcf18247847cdb310c853d263d602741655b03365203fb1b49d2970` |
| Independent blob metadata | `20261227T124259672Z-27595-rcoxgk` | Recorded in run |
| Complete blob content readback | `20261227T124334488Z-29186-73zhmm` | `4d5753c095b5c901ea2dee24799a8292c39514629c1419916c02f2482079362e` |

The [installed readiness diagnostic panic](roster-panic-recheck-1242.md) happens before the scheduler observation. The current local Rust source has a fallible candidate and a source regression test, with no governed Rust execution or qualified installed artifact established here. Peer verification timed out. The original governed large-pack verifier remains in the queue, PID 4260. A fresh capacity sample showed 12,103,012,352 bytes free, disk hard, 12 running grants and two waiters. No synchronization setting, shared worker state or Git reference was modified.

At 12:44 UTC the host reader returned a fresh g1-m12 row under fleet facts, with `execution: null`. It reported store, power and scheduler sources available. The separate remote execution status sampled 16 scheduler worker registrations, zero for g1-m12, eight recovery advertisements and zero retained-lane properties. The remote execution capabilities probe reached the scheduler endpoint resolved from fleet facts generation 13. The targeted worker reader still panicked on the worker read policy number. The host telemetry establishes fleet visibility and the scheduler inventory establishes that this worker is still outside remote execution.

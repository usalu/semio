# History Capability Runner Loss

The terminal History capability run in `🗑️generated/native-runner-loss-recovery-2026-12-04-graph-recheck/history-capability.log` exited 1. Its source snapshot was `sha256:db375e6e18a2`; 534 files in the live tree changed during the run, so any result would apply to that snapshot only.

The log shows a long scheduler capacity wait followed by Cargo orchestration admission and `build:source-admission`. It ends with owned execution `repository:command` (PID 9383) sending SIGTERM to PID 89490 with reason `cancelled`; the scheduler then reports `lost the job runner; resubmit`, reference `4332cbf2`. The log does not establish why the owner cancelled. There is no test result, test assertion failure, compiler error, or evidence that the History law ran.

No application change is justified by this evidence. A fresh coordinated native run is needed to evaluate History against an authoritative current snapshot; it should not overlap the other owner’s heavy Mesh run. The focused inspection searched the complete log for errors, failures, cancellation, signals, runner messages, History, test results and panics; the cancellation and scheduler message were the only matches.

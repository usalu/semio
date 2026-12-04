# Full CAD History receipt verification

The December 1 native History convergence output failed the two-instance case during canonical local-member genesis admission. The December 2 native run of the same suite reported all 16 cases passed, including that case. Its recorded executable is useful prior evidence. The active managed History run will provide current frozen-source evidence.

The ticket's managed test-file validator previously counted only single-line libtest verdicts and asked for a minimum of four History passes. The real output shows bracketed diagnostics after a test label and a standalone `ok` on a subsequent line. The validator now recognizes that output, requires all 16 passes and requires the four named History regression cases plus two-instance convergence to have exactly one passing verdict each. It continues to require one local result row and one root source snapshot binding.

The diagnostic fixture failed before the validator change. The 21-test ticket harness now passes, with a SQLite check for exact required names, uniqueness and the minimum count. The prior 16-test transcript also yielded 16 recognized passing verdicts, including all five named laws, and scoped whitespace checks passed. The published prior transcript lacks a current managed snapshot binding, so it remains historical evidence.

The queued History owner PID 31445 started under the previous validator. A separate observer now waits for that exact owner to finish and checks its existing JSON and stderr with the corrected validator. It launches no extra Cargo command.

The last observed Import Progress run remained active inside Cargo. The Dev graph retry reached 622 owner checks. The independent port 6020 check returned `<urlopen error [Errno 61] Connection refused>`. The current cache rollout observer was still waiting for handover.


### Native wardens and serial successor

The managed History and Engagement attempts each ended after the host memory warden killed a Bun Cargo controller for critical compression. History's controller PID 41159 used 480 MB against a 1,103 MB grant. Engagement's PID 39796 used 733 MB against a 1,665 MB grant. Neither suite produced its named assertions. Both failed receipts were bound to source snapshot `70c3b86786bf`, with 296 scoped inputs reported unchanged. History's exact receipt observer exited 2 with the full suite unverified. Repo recorded that History wrote Cargo.lock back only where the live tree still matched the captured version.

The serial successor validated both real warden terminals and is now waiting for Import Media PID 27700 and Import Progress PID 832. It invokes the normal exact Repo test-file command for History and then Engagement, with distinct result files and no overlap between the two additional compilers. This wait is a coordination decision for this local host following the two concurrent warden kills. No successful current native History or Engagement result is claimed.

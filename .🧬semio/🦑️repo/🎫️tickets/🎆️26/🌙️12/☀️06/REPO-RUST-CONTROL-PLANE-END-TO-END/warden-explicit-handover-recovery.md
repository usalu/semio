# Explicit Warden Handover Recovery

An older Warden can keep its startup inventory while an edited inventory changes the successor's digest. The normal ensure path reports `replacing` and does not signal the owner. The old Warden also ignores SIGHUP. Its existing successor launcher names itself as predecessor, so invoking that launcher externally does not recover the old owner.

The Warden entry now accepts an explicit recovery request on macOS and Linux. It takes the prior PID, exact lock start text, published source digest and expected current source digest. It requires the caller's owned default host capacity directory to match the active directory. It verifies a fresh state, the lock's PID and recorded start, the OS process identity and the exact running Warden entry. Scoped `--within` launches are refused. Routine ensure keeps its current behavior.

The command stages a successor with the expected current source. The successor acknowledges readiness on the inherited private pipe, receives an arm request on a second private pipe and acknowledges again. Recovery repeats the owner, source and candidate checks before delivering one recorded SIGTERM. Pre-release refusal cancels the tentative candidate and preserves the previous Warden. The successor waits for the exact previous owner to exit and for its lock to disappear, then attempts exclusive acquisition without removing a competing lock. The old Warden performs its normal suspension and watermark cleanup.

The command reports `replaced` only after observing the proved successor's matching fresh state. `refused` and `unready` indicate failure before release. `released` means the previous owner was signalled and successor ownership was not confirmed before the deadline. The final state is separate because a graceful signal cannot be reversed. Windows refuses this legacy recovery path because a graceful POSIX signal is part of the protocol.

The entry takes `--recover <pid> <start> <previous-code> <expected-code>` when run through the registered Bun tool. No values were applied to the live PID during this work.

Final run `20261217T085643564Z-95070-710lsk` passed 12 tests with 103 assertions. SQLite independently checked the release decision for eight synthetic owner and successor cases. A harmless subprocess exercised both acknowledgments on inherited file descriptors 3 and 4. The source-digest contract suite also passed. No live Warden start, stop, or repository promotion occurred during validation.

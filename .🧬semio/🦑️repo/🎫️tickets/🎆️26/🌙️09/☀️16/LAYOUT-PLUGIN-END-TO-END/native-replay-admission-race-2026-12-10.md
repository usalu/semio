# Native Replay Admission Race

The command and action dispatch paths reserve refusal custody, exchange the guest command, take a SpawnJob owner and mount it in the kernel pool. The pool idle loop can advance that claim immediately after the mount response, before the dispatch function returns its InvocationResult to Shell. Both the idle runner and explicit KernelClient advance discard successful ExchangeOutcome values, including already acknowledged typed pages. Consequently a consumer registered only after dispatch returns cannot protect even the first original turn.

Shell command dispatch captures ActiveSession and applies its result through apply_settled_session_command, but replay outcomes never reach this caller. The existing same_session comparison covers plugin, instance and app, not an activation generation. It cannot alone qualify replay ownership across replacement or reactivation.

A safe implementation needs a pool-visible consumer reservation installed atomically with mount, before either advance path may run; it must retain the full original outcome, apply or retire it through the captured Shell activation, and separately suppress verification outcomes. The producer must have a real draining consumer before admission. Refusing every mount would prevent loss but break unrelated replay-backed commands; a Shell-only session guard or an unconsumed queue would not resolve the race.

No production code was changed and no tests were run in this investigation.

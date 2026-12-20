# Silent gate compile repair

The pinned wasm32-wasip2 component run 20261220T060441858Z-92083-tbhpaf failed with E0599 at semio-plugin-retained-command-operation: StepContext::clear_silent_gate does not exist. The silent-gate diagnostic is owned by StepLedger, where clear_silent_gate is unconditional and resets the current thread's record, detail, ring and owner chain before a new attempt.

The operation now calls semio_framework_job::StepLedger::clear_silent_gate(). The context crate previously imported StepLedger privately even though existing downstream callers name it through semio_framework_job; it now publicly reexports the already-public ledger type, which reaches the job crate through its existing wildcard export. No new dependency or conditional compilation was added. One identical stale caller in the Process3d production-envelope test was updated. A scan of framework, S and Hub Rust sources found that single additional stale call.

No heavy build or sealed snapshot was changed. Existing job budget tests exercise clearing a silent gate and its detailed diagnostic; they were not run here. The next component build must verify compilation and wasm behavior.

# Publication recovery initialization

The managed WASI build reported two missing `publication_recovery_scope` fields in reserved and direct emission constructors. Both now initialize the optional original receiving outcome to `None`, the same initial state as existing publication constructors. The dispatch constructor and two test fixtures also lacked that field and now initialize it identically. A bounded census checked the other named constructors, including fairness and retirement-authority fixtures. Once installed, the existing owner and retirement paths preserve the recovery scope until it has been resolved.

The retained-operation owner passes `repo limits`. Existing publication retirement tests cover recovery identity and close behavior, but were not compiled or run. The next managed WASI run must verify the Rust graph. No heavy compiler was started.

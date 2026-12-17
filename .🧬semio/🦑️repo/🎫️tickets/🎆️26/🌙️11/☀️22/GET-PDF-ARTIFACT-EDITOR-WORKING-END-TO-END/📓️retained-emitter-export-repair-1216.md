# Retained emitter selection export

The retained e246 owner twice reported that `descriptorEmitterPreparedRequestSelectionV1` was not exported while loading its live implementation. The held component planner and prepared playground both imported the function, and the shared selection fixture expected it, but the emitter contract no longer declared it. This was deterministic source skew, not a transient Cargo failure.

The emitter contract again exports the shared selection function. It uses the existing schema's `retainedVerificationVariants`, the source-cut presence and the existing generic emitter selector, so BIM, CAD and PDF retain their exact-cut pin verification and unrelated pinned requests keep their existing behavior. No emitter receipt verification was bypassed. The managed test `20261216T051611050Z-56170-m0m46q` passed four tests and 32 assertions, including the independent SQLite selection model and a newly added PDF held-preparation roster case.

The running owner's log subsequently passed source loading and entered playground bootstrap and lease sweep. This does not yet prove emitter verification, component production or browser activation; the owner was not restarted or duplicated.

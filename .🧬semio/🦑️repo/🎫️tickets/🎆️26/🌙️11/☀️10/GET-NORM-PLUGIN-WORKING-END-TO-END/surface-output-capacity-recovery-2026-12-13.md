# Surface output capacity recovery

VE29 run 20261213T020515643Z-93374-0jamgz failed E0599 because the reactor retry predicate calls SurfaceReconcileOutputs::fresh_capacity, absent from the UI runtime output owner. Retained g1-m05 revision .cache/f/lost/1797002620943-000148-g1-m05 carries the missing method. Removing only its method and docstring reproduces the live preimage exactly. After a guarded reread the retained version was restored.

The method counts pairs of free usable registry entries and queues, excluding pending returns and exhausted epochs, with contention returning None. Its eligibility conditions match try_reserve. The change restores the existing interface used by the reactor; no broad Cargo run was started. The downstream build and behavior remain to be verified by a normally admitted retry.

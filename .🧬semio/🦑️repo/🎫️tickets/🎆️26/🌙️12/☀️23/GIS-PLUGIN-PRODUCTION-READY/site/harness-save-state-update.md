# Current saved-state harnesses

Both harnesses accept the actual saved status with or without a terminal period and arm their save observers before imports. A fast save need not paint an intermediate saving state.

`map-reopen.mjs` verifies imported feature values by export, waits for the saved status, and retains post-reload reconciliation of all features and batches. `importAndValidateMs` includes that semantic export, so it is not pure import timing. `native-firefox.mjs` checks exact library row counts and active identity, waits for the active row’s persisted changed timestamp to advance after import, then checks the same identities and timestamp after offline reload. The browser store updates that timestamp as part of its save transaction. Firefox still does not check semantic document contents.

Both scripts passed Node syntax checks, including Map after the metric rename (run `20261231T190323881Z-23085-1ts9gr`). No browser was launched; the updated interactions remain to be verified on the candidate.

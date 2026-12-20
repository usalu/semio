# Component Storage Reconciliation

The stock Note Wasm pass reached the storage gate, whose required `reconcile` port was absent from the real component-pass caller. The authored gate fixture requires a stale mounted availability figure to be reconciled before parking. The driver now supplies a real checked port: it observes the authenticated mounted image and host, invokes the existing bounded APFS container-free probe, and applies the existing host-capped availability policy only to that same mounted image device.

The correction expires at the existing declared interval, reduces for subsequently observed writes, is capped by current host headroom and the other write mounts, and never credits a zero/latching volume. Other platforms, unmounted roots, or unavailable container observations retain the physical reading. It does not detach, alter custody, lower reserves or suppress errors. Cancellation is checked around the probe.

The new gate integration and correction cases passed three tests and 12 assertions, including an independent SQLite decision. The complete existing storage-gate suite passed 23 tests and 986 assertions, including its Python model and stale-mounted scenario. No compiler was launched; a stock Note replay is still needed for live integration.

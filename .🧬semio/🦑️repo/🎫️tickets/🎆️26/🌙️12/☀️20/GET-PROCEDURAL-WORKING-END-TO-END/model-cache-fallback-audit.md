# Model unit-cache fallback audit

Active model lane `pbfc3dc` was newly created for the Procedural component and initially recorded 599 bytes; its target `t-ce555540` is in that lane, separate from the prior component run reports `wr9Swux` and `wFEIFR1`. Without the shared unit-cache wrapper, no cross-lane cache restoration is established: the pass is effectively cold except for outputs generated within its own lane. This creates time and disk risk.

The component pass explicitly sets `RUSTC_WRAPPER` to its scheduler before applying the optional unit-cache chain. If cache wrapper selection is absent, source shows scheduler remains the default; missing cache alone does not establish an admission bypass. The actual live child environment and whether this fallback was used were not established in this read-only audit. No process or source was changed.

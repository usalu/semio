# Dependency collection and host space

The workspace dependency store and the declared SemioBuild machine state are different APFS devices in one physical space pool. The workspace dry run found five small generations. The dependency owner's managed-state plan found six old generations, with 3.43 GB of candidate allocation before accounting for shared blocks and any concurrent writes.

The normal dependency collector, run with the declared SemioBuild machine-state directory, rechecked eligibility under the managed leases and reported six generations retired. The host still reported under 3 GiB shortly afterward. These figures measure different things and concurrent compiler storage is changing, so the recorded generation extents are not presented as host bytes reclaimed.

The repository exact-lane operator previously returned held for the workspace native lane and both managed Nest release lanes. The interrupted managed lane records a restart hold through 22:53:35 UTC. No lane removal ran at this point.

After the scheduled restart hold expired, the exact-lane operator reported the earlier interrupted Nest lane p27d234 eligible. The newer release uses a different lane with the same crate key. The collector rechecked ownership and reported removal of the earlier lane only. Host availability rose from about 2.80 to 5.20 GiB over those samples. This still falls below the native lane and browser release reservations.

The managed content cache then reported 2,102.6 MiB freed while preserving its live-holder data. This allowed the combined Editor and session check to enter Cargo.

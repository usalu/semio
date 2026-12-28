# Managed partition recovery

Both current-policy project queries refused before target lookup because the native Rust partition image is missing. This makes the sealed graph unavailable as an alternative to the running descriptor planner. Fleet blocker `g1-m11-890` records both the refusal and the proposed managed repair. The previous targeted fleet launch still refused because its replica cut was stale.

A bounded cache dry run found no idle compiler lane. A graph-only dry run reported 35 MiB free in the graph image and only 14 MB of unreferenced inventories eligible for collection. Twenty-three selections were protected by plans, pins or recent writes. No lease, image or active cache was removed.

The repository doctor identifies managed tooling setup as the macOS provisioning route. Its setup schema specifically authorizes `repo tools setup toolchains rust` to create the dedicated compiler partition, so that narrower route was started. Run `20261226T214728703Z-12888-sm3571` was live and awaiting admission. The descriptor and Cargo commands continue through their existing handles.

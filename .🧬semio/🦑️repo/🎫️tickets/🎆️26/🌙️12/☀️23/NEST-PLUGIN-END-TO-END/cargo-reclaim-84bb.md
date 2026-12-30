# Cargo reclaim after 84bb admission

The active machine state has Cargo lanes under /Volumes/SemioBuild/state/b/r/m/u/l. The recorded logical sizes of our earlier descriptor lanes are q04e139 2,412,072,898 bytes, q42fb34 1,811,949,413 bytes and qd700ac 1,820,900,907 bytes. The new q8aa234 receipt recorded 595 bytes. These measurements do not prove physical reclaim, lease availability or permission to retire. Product lanes have an exclusive claim and a retention window; the owner determines eligibility.

Native auto reclaim derives /Volumes/SemioBuild/state/b/r/.rust-reclaim/m and checks that its parent exists before claiming. The parent /Volumes/SemioBuild/state/b/r/.rust-reclaim was absent at observation, accounting for the unavailable branch for this unit root. Do not hand-create the control or delete a lane.

Current cache-gc source explicitly routes `repo cache gc --area=unit-cache --dry-run` (or cargo-store) to the same managed Rust image reclaim and idle-lane owner; it honors compiler locks, build leases, and running builds. Select the actual declared machine state, inspect the plan, and do not infer reclaimed bytes until reported. This source route qualifies the general help text that Cargo areas are owner-controlled. No collection was run in this audit.

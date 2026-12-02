# Current 5D clock replay probe

The ticket's `5d-clock-stride-probe.rs` was compiled directly with the retained nightly rustc against the current framework `ClockStride` source and ran successfully. It confirms deterministic replay of identical samples, a different calibrated sequence under synthetic zero/MAX samples, and refusal of a backwards reading. This is the shared clock behavior used in the 5D replay diagnostic; it does not run the 5D host, its fixture, or its integration suite.

The retained 3D and 5D test executables inspected in the earlier native suite audit remain unavailable. Existing focused relink routes either require old dependency identities that have been overwritten, or rebuild a substantial 3D/5D dependency closure. They cannot establish a current integration verdict as a lightweight leaf run. No Cargo build, Rust source edit, or cache cleanup was performed.

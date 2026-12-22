# brep Cargo.lock refresh (22 Dec 2026)

- Symptom: the second Flow launch stopped with `CargoLockRefused` for `extensions/📐️brep`. No Rust was compiled for brep in that launch.
- Cause: brep's `Cargo.toml` (modified 05:51 on 22 Dec, not by this session) gained 14 path packages, including `semio-os-flow`. They pull in registry packages the lock did not contain, and a build never adds those.
- The prescribed `repo cargo … update --workspace` was refused by the installed `repo` (`stale-binary-contract`); `repo dependencies lock --scope` failed with "Declared current lock scope required".
- Resolution: native `cargo update --workspace`, which resolves only and compiles nothing. The lock was first seeded with versions already pinned in the Flow artifact, hub and root locks.
- Result: 101 registry packages before, 401 after; none removed or moved, and no version that those locks did not already contain. `cargo update --workspace --locked --offline` passes.
- Not shown by this: that brep compiles.

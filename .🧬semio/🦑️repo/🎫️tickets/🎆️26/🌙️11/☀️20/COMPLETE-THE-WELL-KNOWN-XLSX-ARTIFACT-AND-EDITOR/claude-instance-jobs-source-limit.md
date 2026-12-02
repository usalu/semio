# semio-plugin-instance-jobs source limit

Limit: `rust-source-boundary` in the crate Cargo.toml (262144 bytes, 32 files), enforced in `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🎟️admission/🟦️.ts`. It sums the bytes of the compiled source closure for the unit's cfg (the `mod`/`#[path]` closure, plus `include_str!` files).

Cause: the lib closure (19 files) was 263823 bytes, 1679 over. Test modules were already out of the closure (`🧪️tests/🧷️declared-capture` crate).

Fix (cohesive domain cut, performed by a concurrent agent; verified here): the 26.6 KB `🏷️reserved` preparation module became its own crate `semio-plugin-instance-reserved` (`../🏷️reserved`, project `@semio-tech/plugin-instance-reserved-rs`). `jobs` depends on it and no longer declares the module.

Result: 17 files, 237160 bytes, about 24.8 KiB under the limit (was 263823).

Verification:
- `repo run @semio-tech/plugin-instance-jobs-rs:check --lang=en`: exit 0, no boundary breach.
- `:test`: exit 0 (31 of 44564 used files changed on the live tree during the run; result describes the snapshot).

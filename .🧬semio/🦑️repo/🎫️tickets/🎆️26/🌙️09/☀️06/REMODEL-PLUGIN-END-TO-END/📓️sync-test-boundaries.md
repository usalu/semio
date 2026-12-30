# Store sync test boundaries

The shared link-shortage and echo-suppression laws now run in the existing cross-platform `semio-os-store-sync-tests-1` companion using the same fixtures and public sync API. The native folder-byte security law and off-runtime reactor law run in `semio-os-store-sync-tests-3`. The folder helper is exposed only through the existing `testing` feature; the ordinary native release exports are unchanged. The reactor law enters the same process-wide reactor via its public wrapper.

`repo limits` now reports 3,878 / 4,000 active lines for `semio-os-store-sync` and 3,975 / 4,000 for `semio-os-store-sync-native`; neither is over. The first companion is at 3,726 / 4,000 lines and 254,127 / 262,144 bytes, so it remains close to its own source limits. The scoped offline Cargo update reconciled the root lock and selected no new package versions. Compilation and test execution were not started, per the active capacity constraint.

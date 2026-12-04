# Native Array Compile Conflict

The native focused test snapshot 76b277cd0cbe failed because the fixed array tuple macro added `NativeReceive` implementations for lengths 2, 3 and 4 that overlap the existing const-generic array receiver. The same duplicate declarations produced the reported associated `new` errors. The conflict was still present in the live tree.

Removed only the duplicate `NativeReceive` block; the tuple-to-array mapping implementations, tuple4 receiver, and const-generic array receiver remain. Added a compile-level law for lengths 0, 2, 3, 4 and 5 and the three tuple mappings. Extended the existing JSON/serde-backed actual receiving law to exercise lengths 2 and 4 alongside its existing length-3 and cancellation cases. The changed initial files parse with nightly rustfmt; `repo test-file --dry-run` selects `semio-framework-value-native-owned --lib`. Native compile and tests remain pending the coordinator’s separate-workspace rerun.

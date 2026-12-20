# 🩹 First Errors of `semio-framework-repo-compiler-scheduler` (tests)

Workspace `Cargo.toml`, revision `tree-20261220T1200`, checked on g1-m10 at 2026-12-20T13:37:25Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --jobs 4 -p semio-framework-repo-compiler-scheduler -p semio-framework-native-storage-verification -p semio-framework-native-storage-mount-directory -p semio-framework-native-storage-platform-contract -p semio-framework-native-storage-birth -p semio-framework-native-image-grow -p semio-framework-native-image-attach -p semio-framework-native-image-shard-growth -p semio-framework-native-storage-owner -p semio-framework-native-directory-grow -p semio-framework-native-storage-retirement-file -p semio-framework-native-storage-sibling -p semio-framework-native-storage-measurement -p semio-framework-native-storage-journal -p semio-framework-native-storage-borrower -p semio-framework-native-storage-backend-selection -p semio-framework-native-storage-port -p semio-framework-native-storage-retirement-backend -p semio-framework-native-storage-mapping -p semio-framework-native-storage-root-capability -p semio-framework-native-storage-contract -p semio-framework-native-storage-retirement-contract -p semio-framework-native-storage-cleanup-state -p semio-framework-native-storage-whole-decisions`

## Error 1 (🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔖️owned-growth/🔌️delivery/🦀️.rs:41)

```text
error: couldn't find file `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔖️owned-growth/🔌️delivery/🧪️tests/🦀️.rs`
  --> 🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔖️owned-growth/🔌️delivery/🦀️.rs:41:1
   |
41 | mod tests;
   | ^^^^^^^^^^
```

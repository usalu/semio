# 🩹 First Errors of `semio-framework-physical-lock` (wasm)

Workspace `Cargo.toml`, revision `tree-20261222T0000`, checked on g1-m02 at 2026-12-22T06:09:49Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --lib --target wasm32-wasip2 --message-format=json --jobs 4 -p semio-framework-runtime-language -p semio-framework-capacity-ledger -p semio-framework-capacity-estimates -p semio-framework-capacity-sampling -p semio-framework-warden-pause -p semio-framework-repo-run-record -p semio-framework-checkout-snapshot-lease -p semio-framework-repo-compiler-scheduler -p semio-framework-native-storage-mount-directory -p semio-framework-native-storage-platform-contract -p semio-framework-native-image-attach -p semio-framework-native-image-shard-growth -p semio-framework-native-directory-grow -p semio-framework-native-storage-retirement-file -p semio-framework-native-storage-measurement -p semio-framework-native-storage-metadata -p semio-native-build-component-pass -p semio-framework-process-stdio -p semio-framework-physical-lock -p semio-framework-process-lease-transaction -p semio-framework-process-identity -p semio-framework-tool-registry -p semio-framework-process-owned-child -p semio-framework-agent-sessions`

## Error 1 (🧰️framework/🔨️modules/🏃️process/🔒️leases/📁️physical/📦️packages/🦀️rust/../../🦀️.rs:80)

```text
error[E0425]: cannot find function `same_file` in this scope
   --> 🧰️framework/🔨️modules/🏃️process/🔒️leases/📁️physical/📦️packages/🦀️rust/../../🦀️.rs:80:13
    |
 80 |         if !same_file(&self.file, &self.path)? {
    |             ^^^^^^^^^ not found in this scope
    |
note: found an item that was configured out
   --> 🧰️framework/🔨️modules/🏃️process/🔒️leases/📁️physical/📦️packages/🦀️rust/../../🦀️.rs:112:4
    |
111 | #[cfg(unix)]
    |       ---- the item is gated here
112 | fn same_file(file: &File, path: &Path) -> io::Result<bool> {
    |    ^^^^^^^^^
note: found an item that was configured out
   --> 🧰️framework/🔨️modules/🏃️process/🔒️leases/📁️physical/📦️packages/🦀️rust/../../🦀️.rs:134:4
    |
133 | #[cfg(windows)]
    |       ------- the item is gated here
134 | fn same_file(file: &File, path: &Path) -> io::Result<bool> {
    |    ^^^^^^^^^
```

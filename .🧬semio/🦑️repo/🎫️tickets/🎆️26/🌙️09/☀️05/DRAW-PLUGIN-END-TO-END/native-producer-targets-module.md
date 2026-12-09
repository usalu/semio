# Native producer targets module

`targets.rs` and `🧪️tests/targets.rs` were both missing (the manifest declares the `targets` test); checked twice before writing, neither existed.

Implemented in `🧰️framework/.../🕸️graph/🏭️native-producer/`:
- `Owner { name, root, workspace, owns_script, native }`, `script_basename()` (`📜️script.ts`, from schema `Targets.scriptBasename`), `normalize(key, value, owner)`.
- Port of the TS pipeline (`target-policy`, `project-assembly`, `🎚️mode`): targetDefaults merge, `command` shorthand, executor and script-owner `cwd`, placeholder resolution, cache class decisions (continuous, uncached, cachedExact, class rows, declared decisions validated against the closed decision table), native input groups, scheduling and test exclusions, outputs admission, serial targets, build modes (bilingual conflict error).
- Limits: a cache claim whose key needs a command closure is withdrawn for non-native targets; closure inputs, precision rules and generator contracts are not ported.

Test: `cargo test` (nightly, real rustc because the repo launcher shim refused ingress): lib 14 passed, `targets` integration 8 passed, 0 failed.

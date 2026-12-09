# Repo CLI Restore

## Cause
`🏭️native-producer/🦀️.rs` declared `pub mod targets;` but `targets.rs` never landed (the port of the JS target inference), so the `repo` CLI build failed.

## Change
- `🕸️graph/🏭️native-producer/targets.rs` (new): `Owner`, `normalize`, `script_basename`. Ports `🎯️target-policy` (cache classification, continuous/uncached/cachedExact/targetClasses, declared-decision validation against the closed cache classes, output admission) and the parts of `🧱️project-assembly` that `normalize` needs (targetDefaults, command shorthand, owner script cwd, native inputs, scheduling and test exclusions, serial targets) plus `🎚️mode` build modes. A cache claim that needs a command closure is withdrawn for non-native command targets. Native-execution targets are exempt from output admission.
- `🧪️tests/targets.rs` and `🧪️tests/targets.json` (new): required by the `[[test]] targets` entry of the crate manifest; vectors plus validation of every decision against `🏃️execution/🧬️schema/💾️cache.json`.

## Not ported (needs a command closure or the full schemas)
Generic and native command-closure inputs, input precision, generator contracts, work-class and execution-kind schema validation (only the kind string is read).

## Results
Native `cargo test`: 14 lib tests and 3 `targets` tests pass.

## Install
`repo run repo-mcp:install` finished with rc=0 and installed `~/.local/bin/repo`. `repo scheduler status` works, with no "registry handoff refused".

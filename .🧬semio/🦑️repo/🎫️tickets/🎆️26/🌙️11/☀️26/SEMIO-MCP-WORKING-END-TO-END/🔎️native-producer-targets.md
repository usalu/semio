# Native producer `targets.rs` restored

## Root cause

`.gitignore` line `target*` matched `targets.rs`, `🧪️tests/targets.rs` and `🧪️tests/targets.json`. Replication and the build snapshot skip ignored files, so the module the other agent wrote never reached this machine and `repo run repo-mcp:install` failed with "module targets has no single matching file". Fix: three negations right after `target*` in `/Users/ueli/Documents/semio/.gitignore`. After that the other agent's `🧪️tests/targets.rs` replicated here, so my first version of that file was overwritten and mine moved to `inference-vectors.rs`.

## Files (under `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🏭️native-producer/`)

- `targets.rs` (new): `script_basename`, `bare_name`, `Owner`, `native_inputs`, `infer` (faithful pipeline), `normalize` (infer plus the cache clamp).
- `🧪️tests/targets.json` (new): 616 policy and 6 native-group vectors from the real TS functions (`graph-inputs-oracle.mjs`, run with `node --experimental-transform-types`).
- `🧪️tests/inference-vectors.rs` (new) and a `[[test]]` entry in `📦️packages/🦀️rust/Cargo.toml`.
- `🧪️tests/targets.rs`: written by the other agent, left untouched; `targets.rs` satisfies it.
- `/Users/ueli/Documents/semio/.gitignore`: the three negations.

## Behavior

- Data-driven: constants from schema `Targets`; cache classes, defaults, uncached/continuous/serial lists, decisions and named inputs from the runtime policy.
- Pipeline: defaults and `command` shorthand, owner cwd, `targetPolicy`, native inputs, serial, scheduling and test source exclusions (non-root, cached, non-native), `cachedOutputsAdmittedV1`, build modes.
- Clamp (in `normalize` only): a TS-cacheable target that runs a command outside the Cargo driver gets `cache:false`; the decision stays in `metadata.semio.cache`.
- Deviations: native-kind execution targets count as declaring their outputs (the Cargo build stays cached), and keep the bare native skeleton without the test default inputs.
- Not ported: command-closure inputs, expanded dependency lists, precision rules.

## Result

`repo cargo --store=shared --configuration=prototype -- test --manifest-path <crate>/Cargo.toml`: lib 14 passed (includes `declared_targets_carry_the_inferred_inputs_outputs_and_cache`), inference-vectors 2 passed, targets 7 passed, 0 failed.

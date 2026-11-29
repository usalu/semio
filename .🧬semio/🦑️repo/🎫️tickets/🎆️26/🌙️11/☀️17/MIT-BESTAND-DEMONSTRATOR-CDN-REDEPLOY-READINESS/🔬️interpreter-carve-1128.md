# Interpreter Carve: Instance Opening and Invocation Layer

## Policy
Source admission for `semio-plugin-interpreter` refused at 32 files / 262144 bytes (`🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🎟️admission/🟦️.ts`). The limit was not touched.

## Choice
Carved the upper layer `🏗️instance` (CoreInstanceOpening, invocation, burst, control, memory, host, trace) into the new crate `semio-plugin-interpreter-instance` (`🏗️instance/📦️packages/🦀️rust`). It is a strict top layer: nothing below it references it except the lib re-export, so dependency edges are one-directional (instance -> interpreter). `🧊️prepared` (PreparedCoreInstance, image wire) is used by `owned-semio-boundary/preparation`, so it stays in the interpreter and moved to `🧊️prepared-instance`. `copy_image`/`copy_image_segment` (StepContext users) moved to the new crate.

## Sizes (release source closure, non-test)
| crate | files | bytes |
|---|---|---|
| semio-plugin-interpreter | 15 | 163124 (159 KiB) |
| semio-plugin-interpreter-instance | 8 | 103157 (101 KiB) |

Before: about 266 KB, 21+ files. Interpreter now has about 99 KB headroom.

## Changes
- Interpreter exposes `pub mod machine` (explicit re-export list of the machine model and execution primitives); `pub(super)` data types of `core-types-and-module-model` and `instance-state` are now `pub`; `PreparedCoreInstance` fields, `matches_module` and `seal` are `pub`; the three `testkit_*` CoreInstance observers moved from the instance trace into `instance-state` (inherent impls need the owning crate).
- Dropped the unused `semio-framework-job` dependency (normal and dev) from the interpreter.
- New `INSTANCE_SOURCE` const, hashed into `owned_engine_identity` in the runtime next to `INTERPRETER_SOURCE`.
- Dependents moved directly to the new crate: runtime, imports, host wake root test, core-laws (and its five `🧪️tests/🔬️*` files).
- Registered: root `Cargo.toml` members and `workspace.dependencies`, `📋️build-owners.json`, `.cargo/config.toml` (opt-level 3, hot path), profile constraints JSON (3 places) and its consumption test list, root `Cargo.lock`, `🧰️framework/Cargo.lock` and 18 plugin artifact lockfiles.

## Verification (release, shared store, parallelism 4, serial)
- `check` interpreter lib: ok.
- `check` `🖨️describe` manifest (pulls runtime, imports, instance, interpreter): ok.
- `test` interpreter lib: 8 passed.
- `test` core-laws lib (instance-opening, throughput, host-import, metering, numeric-execution via the new crate): 25 passed.
- `test` new crate lib: 7 passed, 6 failed. Not caused by the carve: the failures are budget-pinned laws that the in-flight growth of `CoreInstanceOpening` (size_of = 1648 bytes, probed; the prepared-opening test grants 1024 copy bytes) and the new uncommitted `🚀️burst` path break; disabling burst did not change them, and layouts do not depend on crate boundaries. The one carve-induced failure (fixture path) was fixed.
- Not run: host wake root test (only a `use` path change) and the cold wake dependency tree.
- Note: the new crate's test unit peaked at 1774 MB, above the 1536 MB library budget (advisory, "not on the carving list").

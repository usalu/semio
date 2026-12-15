# Value Native Decoding Split (2026-12-14)

Cause: `semio-framework-value-native-decoding` closure was 259019 bytes (99% of the 262144 cap).

## Result

| Crate | Dir (under `🧰️framework/🔨️modules/🌱️value/🛬️decode/`) | Contents | non-test / with tests (bytes, files, raw lines) |
|---|---|---|---|
| `semio-framework-value-native-decoding` | `📦️packages/🦀️rust` (root `🦀️.rs`) | `NativeDecodeControl` and its ledger, work, maximum, allocation, construction, recipient, child, `continuation_retirement` | 161704 / 16 / 1017 and 163544 / 17 / 1034 (62% of the byte cap, 38% under) |
| `semio-framework-value-native-decoding-retirement` (new) | `♻️retirement/📦️packages/🦀️rust` (lib path `♻️retirement/🦀️.rs`) | original retirement loans (`NativeRetirementDecodeControl`, `NativeDecodeCloseControl`, `NativePreparedDecodeControl`), retirement continuations (`NativeRetirementDecodeContinuation`, `NativeDetachedRetirementDecodeContinuation`, `NativeDecodeFrame`) | 99149 / 3 / 568 and 102224 / 4 / 583 (39% of the byte cap, 61% under) |

The new crate depends on the core, never the reverse. Source files did not move (`🫴️recipient/🔁️continuation/🦀️.rs` is a `#[path]` module of the new crate).

## Why the cut is here

Every module of the core is an inherent `impl NativeDecodeControl`. Rust forbids inherent impls from another crate, so the cut followed the type boundaries that remain: retirement loans and continuations only hold `&mut NativeDecodeControl`. Four control methods built leaf types and would have formed a cycle. They became extension traits in the new crate:

- `NativeDecodeWithRetirement`: `with_retirement`, `prepare_failure_storage`, `run_prepared_work`, `close_retirement_recipient`
- `NativeDecodePauseWithRetirement`: `pause_with_retirement`
- `NativeDecodeContinuationWithRetirement`: `with_retirement_recipient`

Core visibility changes: all fields of `NativeDecodeControl` and `NativeDecodeContinuation` are `pub`; `allocation::Binding`, `NativeDecodeControl::continuation`, `validate_continuation`, `validate_continuation_work`, `with_work_recipient_matching` are `pub`. The `native-continuation` test target moved to the new crate.

## Callers (no shims)

About 110 source files in about 120 crates were rewritten by script (`rewrite` in the scratchpad; use-tree aware): moved names now come from `semio_framework_value_native_decoding_retirement`, files calling the four traits' methods import the trait, and every crate whose closure mentions the new crate got a path dependency (dev-dependency when only tests use it). Facade paths such as `semio_framework_value::native_decoding::NativeRetirementDecodeControl` were rewritten to the new crate directly.

Manifests: `🧰️framework/Cargo.toml` members got one line (the crate's `workspace` key is `🧰️framework`); no root `Cargo.toml` change, no `workspace.dependencies` entry existed. `📋️build-owners.json` got `@semio-tech/value-native-decoding-retirement-rs` next to the core. `workspace-membership-audit.py` prints 0 and 0.

## Verification state

- Layout check (`--workspace`) reached the point where every first-party error was fixed iteratively (runs layout1 to layout9 under `🗑️generated/claude-1214/`); the last compiled run (layout9) was clean up to the final fix (import in `🏪️store/📦️codec/📸️native-snapshot/🫴️receiving/🦀️.rs`, applied afterwards).
- Afterwards every `repo cargo` call refuses with `stale-binary-contract` (capacity ledger format 10 is newer than the installed repo binary; background reinstall exits 75 `Computed entry site not ...`). That is another stream's change, not this split, so the final Layout run and the per-crate `-p` checks via `🧰️framework/Cargo.toml` could not complete. The framework manifest also failed earlier on the pixels companion workspace membership (fixed by the coordinator).
- Not verified: `--all-targets` of the new crate and dependents (test targets).

## Second target

`semio-ui-contract-values` was not started.

## Final verification

After the repo binary recovered: `check -p semio-framework-value-native-decoding-retirement --manifest-path 🧰️framework/Cargo.toml` exit 0 (`leaf2.txt`). Layout `--workspace --keep-going` (`layout15.txt`): the only remaining error is `E0425 cannot find value bytes` in `✏️s/.../🖍️drawing/.../👥️presence/🦀️.rs:117` (draw plugin, not touched by this split); no error in the decoding crates or any dependent. Dev-dependency entries on the new crate were moved to `[dependencies]` for every crate whose lib closure uses it.

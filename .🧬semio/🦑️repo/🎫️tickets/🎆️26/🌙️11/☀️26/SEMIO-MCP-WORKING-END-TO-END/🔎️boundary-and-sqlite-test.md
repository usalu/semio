# Source boundary splits and guest-input-slot test repair

## 1. Source boundary (4000 active lines per crate)

`semio-framework-3d-brep-boolean` was at 4033 lines. Its closure also pulled in `semio-framework-3d-brep-construction`, which was at 4073 lines. Both were split along domain lines.

### Boolean

- New crate `semio-framework-3d-brep-boolean-certified`, in `🛠️operations/🔀️boolean/🧱️certified-boundaries/📦️packages/🦀️rust`.
- The crate's lib is the existing `🧱️certified-boundaries/🦀️.rs`, with its orthogonal, bore and coaxial-cylinder recipes.
- `BooleanOp` and its `artifact_retire_leaf!` impl moved into that crate, because the recipes need it and the orphan rule forbids the impl in the parent.
- `semio-framework-3d-brep-boolean` re-exports `BooleanOp` and exposes the new crate as `certified_boundaries`, so existing `semio_framework_3d_brep_boolean::certified_boundaries::*` and `::BooleanOp` consumers are unchanged.

### Construction

- New crate `semio-framework-3d-brep-solid-boundaries`, in `🛠️operations/🧿️solid-boundaries/📦️packages/🦀️rust`.
- The five certified boundary recipe modules moved into it: `point_hull`, `prism_boundary`, `circular_prism`, `skew_box_clip`, `conical_frustum`.
- Their folders were moved under `🧿️solid-boundaries/`, and `crate::primitives` became `semio_framework_3d_brep_construction::primitives`.
- All consumers were rewritten to `semio_framework_3d_brep_solid_boundaries::…`: 15 source files under `⚙️engine` and the step ap214 `retained-read` module. They need no compat layer.
- The dependency was added to these crates:
  - `engine`
  - `mesh-io`
  - `solid-topology`
  - `solid-transaction`
  - `native-registry`
  - the step `📐️geometry` crate, plus its workspace dependency entry

### Registration

- `🧰️framework/Cargo.toml`: `members` entries and `[workspace.dependencies.*]` entries for both new crates.
- `📋️build-owners.json`: an entry for each new crate.
- `Cargo.lock`: updated by cargo when the crates were built.

### Headroom

Estimated from my own line counts, which run about 75 below the checker's. This is not a measured result.

| Crate | Active lines |
| --- | --- |
| boolean | about 3400 (about 85 %) |
| construction | about 3370 (about 84 %) |

The first `repo cargo check` after the split passed source admission for construction and solid-boundaries.

## 2. guest-input-slot.rs

- `close_retirement_recipient` and `ControlledRetirement::step(grant)` no longer exist. The retained-close API now takes `(body, effect[, reply])` and returns an `OriginalRetirementPoll`.
- The test now uses two local helpers over `semio_framework_value_testing_admission`:
  - `close_encode` runs one funded `driven` turn around `NativeEncodeControl::close_retirement_recipient_into` / `recover_close_retirement_recipient_into`.
  - `step_owner` runs one funded `bank_run` turn around `with_original_invocation` and `ControlledRetirement::step`.
- This is the same harness pattern as `io/⏱️control/🧪️tests`. The assertions are unchanged.
- `semio-framework-value-testing-admission` was added as a dev-dependency of `semio-os-mcp-plugin-runtime`.

## 3. Results

See the final status in the chat report.

# patchSection diff guard (2026-12-05)

## Root cause

`patchSection` only parsed the number and emitted `ChangeSection`. The guard (`section_plausibility` in 2D, `section_breach` in 3D) lives in the mutation's `diff`, and the mounted commit does not surface a `Fatal` diff outcome as a refusal of the command. The command was accepted (typed operation settled `Ok`, history row `patchSection applied=true`) while the diff itself was refused, so no document change happened but a history row was written. `patchMaterial` does not have this hole because its `handle` runs `material_plausibility` on the candidate before emitting.

## Fix

`patchSection` now checks the candidate with the same guard its diff uses, before any mutation exists, exactly like `patchMaterial`:

- 2D `handle`: `section_plausibility(&candidate)`; 3D `handle`: `section_breach(&candidate)`.
- A rejection becomes `semio_s_fem_app_surface::diff_guard_fault(message)`: one shared helper (FEM 2D and 3D both depend on that crate) building the `Fault` with the framework code `mutation.invariant` (framework-owned EN/DE notice, "Nothing was changed ..." / "Nichts wurde geändert ...").
- The guards themselves are not duplicated; the diff still runs the same function.

## Changed files (under `✏️s/🔌️plugins/🏗️fem/`)

- `⚙️engine/🖥️app-surface/🦀️.rs`: new `diff_guard_fault`.
- `🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎮️commands/🩹️patch-section/🦀️.rs`
- `🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🎮️commands/🩹️patch-section/🦀️.rs`
- Tests (`🧪️tests/🔬️unit/🦀️.rs` of both patch-section folders): the last assertion looked `mutation.invariant` up in the app's own notice table. That cannot hold: `validate_fault_notices` (same test, line before) requires app codes with 3+ segments, and `mutation.*` is a framework code resolved before the app table (`fault_notice`). The assertion now reads the framework notice (`semio_framework::kernel::framework_fault_notice("mutation.invariant")`). A peer/replica rewrote these test files once while I worked; if they were reverted, re-apply that one assertion change.

## Test results (native, `--tests patch_section`, C:\t\fnsec, -j 4)

- 2D `editor_app_2`: 6 passed, 0 failed, including `a_section_patch_the_diff_guard_rejects_commits_nothing_2d`.
- 3D: see end of this file.

Note: the shared disk dropped to 2.5 GB free several times and killed links (LNK1180/1318/1201); results above are from a rerun with space.

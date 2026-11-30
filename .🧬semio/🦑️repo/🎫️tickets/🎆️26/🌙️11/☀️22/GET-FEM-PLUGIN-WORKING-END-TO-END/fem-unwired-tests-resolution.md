
## Resolution (2026-11-29, agent `wire`)

Status: NOT READY. Final audit run (22:37, cached script, 55 minutes): Rust files in scope 2865, test candidates 1290, wired 1278, unwired 11 files / 21 tests, undecided 1 file, unwired helpers 1 (at 11:08: 37 files / 53 tests). The 11 remaining files are listed under "Still to port". None of them was deleted, because no live wired law covers their subject (checked by searching for the same subject names and fixtures).

### Wired and green
- Hub crate `semio-plugin-declared-capture-tests` (lib path `🧵️instance/👷️jobs/🧪️tests/🧷️declared-capture/🧪️.rs`), 5 of 6 tests pass:
  - `typed_command::proof::original_tool_qualification_hands_back_the_same_original_declared_registration` ok
  - `typed_command::wire::original_command_wire_preserves_source_box_and_exact_page_custody` ok
  - `genesis_admission::original_document_genesis_completes_under_the_actual_mounted_header_policy` ok (law json `maximumHeaderCopyBytes` updated to 1048576, the measured `MountedOwnerPolicyV1::INTERACTIVE_COMPONENT`)
  - `genesis_admission::original_pending_initializer_header_denials_and_token_cancellation_keep_actual_custody` ok (phase after envelope admission is 5 or 6, because the envelope admission is multi-turn)
  - `capture::concrete_original_registration_captures_same_rows_and_closes_each_cancelled_prefix` ok (per-turn grant is the production header grant)
- Typed tests (`🎮️command/🎟️typed/**/🧪️tests`) now run through a prelude (`typed-command.rs`) under the production per-turn grant `INTERACTIVE_COMPONENT.preparation`; admission is retried per turn with the `ready!` macro because `admit_original_construction` is multi-turn.
- Product defect fixed: `Wire::admit` (`🎮️command/🎟️typed/📨️wire/🦀️.rs`) refused with "lost its original source" on its second admission turn because it required a non-empty command slot after the first successful construction step moved the command. It now errors only when both command and output are empty. Proof: the native wire law above, red before, green after.
- Test fixture fix: `scalar::Mutation` in the window-config birth fixture now declares `artifact_persisted_binary_operation!`, which `ArtifactApp` requires.

### Red (open)
- `typed_command::source::original_typed_command_source_retains_metadata_caller_and_selected_close`: a pending close under a copy grant one byte below its quoted demand (80 bytes) still posted 992 copy and 880 capacity bytes. Not yet root-caused. `OriginalCallerSourceLoan::close_step` funds from the quote of `retirement_demands()`, and `SealedShared::return_borrowed_alias` self-denies below its quote, so the posting comes from another branch of `OriginalTypedCommandSource::close_step`. Next step: print the active branch.

### Already resolved by peers or HEAD
- 3D diff unit file (`🔺️diff/🧪️tests/🔬️unit`, 17 tests): deleted in commit 763; the same 17 tests exist in `🧊️3d/.../🌐️any/🧪️tests/diff-tests.rs`, wired via `🧪️tests/🦀️.rs` line 58. One test was renamed and changed on purpose: `stable_identity_nested_load_refusal_is_atomic` is now `nested_load_variant_refusal_is_atomic` (error code `mutation.apply.variant-mismatch`, no in-place check). No coverage gap.
- `native/🎛️state.rs` and the interpreter channel fixture no longer exist.
- `🧠️interpreter/🦀️.rs` already declares `checkpoint_tests`.
- `🚪️lifetime` aggregate-admission declaration is in HEAD (restored after I removed it by mistake).
- Concrete-forest example test: already wired in `semio-s-artifact-fem-3d-io` lib (`concrete_forest::tests`, 3 tests, line 161), not run by me yet.

### Feature-driven adapters (not cargo targets)
The 5 FEM adapters (`mutate-fem-2d-1-any-editor-edit-results-transient`, `solves-fem2d-1-continuum`, `solves-fem3d-1-eigen`, `-benchmarks`, `-solid`) and the 4 host adapters (`relay-lifecycle`, `mutate-os-config-ui-preferences/🧩️support`, `mutate-os-config-opening`, `mutate-os-config-merge-policy`) have zero `#[test]` functions. Each sits beside a `🥒️.feature` file and is claimed by an oracles json; the generated test host runs them. `unwired-tests-audit.py` now counts such files as wired.
The guest cold-relay tests (6 files, 6+ tests) are declared from `🖥️host/🧪️tests/🔬️unit/🦀️.rs` as `guest_cold_relay`; not compiled by me.

### Still to port (no covering wired law found), with the API drift that blocks each
- `🧰️.../🔌️plugin/🌱️initialization/🌱️genesis/🧪️tests/📦️handoff` (1 test): `close_owned_store_step` takes an effect, not a grant.
- `👷️job/📨️emission/🎟️capture/🧪️tests` (7 tests): `admit_original_construction` takes 6 arguments; `close_original_retained_step` is now `close_original_retained_effect_step`; `OriginalCallerSourceLoan::admit` gained an argument.
- `🧵️instance/👷️jobs/📥️staging/🧱️components/🏛️declarations/🧪️tests` (1 test): the same `admit_original_construction` and `close_step(effect)` changes, plus missing imports. Partly covered by the two green hub laws above, not equivalently.
- `🪟️window/🎚️config/🧭️owner-registry/🌱️registration/🧪️tests` (1 test): one type mismatch in the retained-step progress.
- `👷️job/🏛️reserved/📌️checkpoint`, `🪆️child-vcs/📌️checkpoint`, `🪆️child-vcs` (1 test each): `crate::original_stream_abort` was removed (commit 706); helpers `turn`, `caller`, `close_original_retained_step`, `admit_owned` are gone; `serde_json` missing in child-vcs.
- `📜️declaration/👁️view/🕳️empty-lanes/genesis-tests.rs` (2 tests): `original_emission_capture_tests` helper missing; other tests already wired in that crate also fail to compile.
- `🪟️window-kits/📇️registry/🌱️original/🧪️tests` (4 tests): imports its own crate and `semio_framework_job` in-crate; needs a hub.
- `🧪️tests/🔬️child-read-capture` (1 test): could not be compiled because `semio-framework-job-worker`, `semio-ui-contract` and `semio-framework-actor` failed to build at that moment; it uses `semio_plugin_testing_laws`.
- Found already wired (audit false positive at 11:08, not compiled by me): `🚪️io/🛂️authority/📤️result/🧪️tests` via `🧠️interpreter/🦀️.rs` line 100, and the host-shim source tests via `🧷️companions/🍇️tests-07`.
- `🧠️interpreter/🏃️runtime/🏗️startup/🧪️tests/🦀️.rs` (2 tests): `#[path="🦀️.rs"] mod` from `actor-clock-host.rs`; not compiled by me.

### Audit script
`unwired-tests-audit.py` now caches the per-file `.rs` mention scan in `🗑️generated/unwired-tests-audit.cache.json` (keyed by mtime and size) and treats files under a `🥒️.feature` directory as wired. The uncached run took 62 minutes; the slow step is the mention scan over about 155,000 text files.

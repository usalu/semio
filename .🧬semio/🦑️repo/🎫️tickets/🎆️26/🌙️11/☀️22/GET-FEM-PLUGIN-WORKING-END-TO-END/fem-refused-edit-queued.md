# FEM: a refused material edit left the Results at "Analysis queued"

## 1. Root cause (verified natively, fixed at the cause)
The bug is upstream of the Results, as suspected, but it is not "a row without a document change": the refused edit was never refused.

- `patchMaterial` (2D and 3D) parsed the value and emitted `ChangeMaterial` without looking at the document's own guard. The guard (`material_breach` 3D, `material_plausibility` 2D) only runs inside the mutation's `diff`, as a `Fatal` message (`mutation.invariant`).
- The mounted typed-operation publication (framework one-item commit, `advance_original_commit`) records the diagnostics of the edit but never applies the merge policy: the legacy batch path rejects with `VcsError::Rejected` when `MergePolicy::rejects(worst)`, the original path does not. So the edit is committed with a Fatal message, its patch is not applied (document unchanged, field keeps `210 GPa`), and the edit is a real history row `Change material "steel"` plus a new content revision.
- Native proof before the fix: `dispatch_refused` of `patchMaterial e = 0` PANICKED with "the operation is refused": the settle returned Ok, i.e. the operation committed.
- The new revision carries an unchanged document. The Results then answer "revision != generation": the stale frame is drawn with `updating results · <case> · Analysis queued`. Undo returns to the old revision (matches again), a valid physics edit solves for the new revision.

Fix: the command validates the candidate against the document's own guard before any mutation exists. A refusal is a typed fault (`fem3d.patch.material-value` / `fem2d.patch.material-value`, EN "This value is not valid for that field of the material.", DE "Dieser Wert ist für dieses Feld nicht gültig (Material)."), and nothing is committed: no history row, no command log entry, no new revision. While there, the three neighbouring refusals of the same command (`material-missing`, `material-field`, `material-value` for unparsable text) were raised as `Fault::from("code")`, which yields the code `app.message` and so never reached the EN/DE notice table that declares them; they are now real typed faults (`Fault::new(App, code, message)`), so all four localise.

## 2. Files changed
- `🧊️3d/.../✏️editor/🎮️commands/🩹️patch-material/🦀️.rs` and `.../📦️packages/🦀️rust/Cargo.toml` (new dependency `semio-s-artifact-fem-3d-guards`).
- `◻️2d/.../✏️editor/🎮️commands/🩹️patch-material/🦀️.rs` and `.../📦️packages/🦀️rust/Cargo.toml` (new dependency `semio-s-artifact-fem-2d-guards`; `Cargo.lock` follows by itself).
- Laws: both `🩹️patch-material/🧪️tests/🔬️unit/🦀️.rs`, 3D `🧮️set-analysis-settings/🧪️tests/🔬️unit/🦀️.rs`, 3D session `🧵️session/🧪️tests/🪪️render-revision/🦀️.rs`.
- Harness: `matrix-v3/checks-results.mjs` (`res.deformation-scale` now also requires the caption to settle in 3D), new probe `matrix-v3/rf-scale-probe.mjs`. Run scripts: `refedit-run.sh`, `refedit-run2d.sh`, `refedit-runsess.sh`.

## 3. Laws and native results (private target `C:\t\re`, `-j 3`, deleted afterwards)
- `a_refused_material_edit_leaves_history_and_document_untouched_3d` (target `editor_app`): refusal carries `fem3d.patch.material-value`, history snapshot (rows, seq, action, applied) identical before and after, document equal. FAILED before (not refused), PASSES after.
- `a_refused_material_edit_leaves_history_and_document_untouched_2d` (target `editor_app`): same in 2D. PASSES after (the pre-fix run was not repeated in 2D; the mechanism is the same code path).
- `an_inadmissible_material_value_is_refused_with_a_localized_notice_{3d,2d}`: e = 0, -1, g = 0, rho = 0, nu = 0.5, -1, NaN, inf are refused with the typed code and a non-empty EN and DE notice; e = 1, nu = 0.49, -0.9, rho = 1 are admitted. PASS (3D failed first on `app.message`, which is how the code-typing defect above surfaced).
- `a_revision_advanced_with_an_unapplied_patch_rebinds_the_finished_generation_without_a_solve` (3D session lib, defence in depth): a finished, validated generation plus a render whose revision advanced and whose document is the same: after admission the generation answers the new revision and no pending solve was prepared. PASSES (it also passes without any runtime change, so this part of the registry is correct; the law pins it).
- `a_committed_deformation_scale_edit_keeps_the_physics_fingerprint_3d` and `..._of_the_demo_3d` (target `editor_app_2`): through the real commit and replay path a scale edit keeps `physics_fingerprint` and a modal count edit changes it, on the concrete-forest boot document and on the bundled demo. PASS.
- Existing `a_display_only_edit_rebinds...` and `a_physics_edit_still_re_solves...` still pass.
- Not green for reasons outside this change: while a peer's retirement edit was in the tree every test that commits an edit failed in `Drop`/`close` with "VCS retirement exceeds admitted original depth" (also the untouched `patch_material_edits_one_property_on_the_live_demo_3d` and `..._poisson_ratio_on_the_demo_2d`); my laws were rewritten to need no committed edit, and the two fingerprint laws passed once the tree healed. A `semio-s-artifact-stdio-contract` import breakage of a peer blocked one `editor_app_2` build for a few minutes.

## 4. Open: a pure display-only edit also sticks on "Analysis queued" in the live wasm (NOT fixed)
New live evidence, probe `matrix-v3/rf-scale-probe.mjs` against the 10:36 wasm (3D, no refusal involved): base `Case: dead`; Deformation Scale 400 -> `Case: dead · Analysis queued` for the whole observation (26 s), Ctrl+Z -> `Case: dead`. So the display-only re-bind of the 11-27 work (`rebind_display_only`) is not effective in the browser, and that is the same state the refusal produced, which is why a display-only edit did not clear it either. The refusal is fixed independently (no revision at all), so `3d.res.error-caption` should pass with the next wasm. Display-only edits remain broken live.

Natively everything the re-bind needs is green: fingerprint equality through the real commit path (above), the registry re-bind with a finished and validated generation (above). What is left are conditions that only exist with a live job; suspects, in order:
1. `finished` is false live because the terminal receipt for the finished generation is not `Validated` for its identity: `RequestRegistry` keeps ONE `terminals[owner]` and ONE `executions[owner]` slot; `MountedState::step` checks commit authority BEFORE `if self.done { Done }`, so an edit landing between `done = true` and the `Done` step turns the job into `fail()` -> terminal `Cancelled`. A rebind that waits for `Validated` then never fires.
2. `prepare_snapshot_read` returns early with progress while a consumer's demand for the new source version is re-verified (`verified_sources`), so admission (where the re-bind lives) is not reached for the new revision.
3. The Results window's render context differs from the admission's (`matches_revision` needs base revision, generation and canonical revision).

Next step needs one wasm with a temporary trace (`[TRACE]`, removed afterwards) in `rebind_display_only` printing per slot: `current.matches`, `validated` (receipt kind), `state.done`, `numerical_done`, `solver.ready()`, both fingerprints, and in `prepare_snapshot_read` whether the early progress return is taken. Then fix at the cause with a law next to `a_revision_advanced_with_an_unapplied_patch_...`. If the cause is suspect 1, the fix is to let a `done` state return `Done` before the commit-authority cancel and keep the law that a running job is still cancelled.

## 5. Other findings
- Framework gap behind the root cause: the one-item commit path never rejects on `MergePolicy` (see section 1). Every other `patch*` command whose guard lives only in the mutation diff (nodes, sections, loads, ...) can still commit an unapplied edit the same way. Not changed here (a framework change, wide blast radius): the proper fix is a policy check in `advance_original_commit` once `ArtifactStoreDiagnosticStage` has its worst level, returning `VcsError::Rejected`.
- The test host ran no visual job, so the live display-only path is untested natively. A host that steps the mounted job to completion (spawn effect -> `MountedJob::step`) is the support needed to law suspect 1.

## 6. Browser
Not runnable against the published wasm for the fix (the new wasm is built by the coordinator). After the publish: `node matrix-v3/run.mjs 3d --only res.error-caption --out 🗑️generated/refedit/r1` (expect: refused edit keeps `210000000000`, caption stays `Case: dead`, no history row, the 200 GPa restore re-solves) and `res.deformation-scale` (now also requires a settled caption; it is expected to FAIL until section 4 is fixed).

READY FOR WASM for the refused-edit fix. Not ready for the display-only caption (section 4).

---

# 2026-11-29 (evening) - agent `rebind`: display-only caption and one-item commit policy

## 7. Item 2: one-item commit policy - gate added, defect reproduced, root path NOT found
- Framework: `advance_original_commit` (`🧰️framework/.../🏪️store/⚙️engine/🧳️bundle/📬️commit/🦀️.rs`) returns `VcsError::Rejected` through the shared `diagnostics::policy_rejection(policy, messages)` (`.../🎮️one-item/📨️diagnostics/🦀️.rs`) once the diagnostic stage has a worst level. Framework law `a_diff_message_the_merge_policy_rejects_refuses_the_commit_with_its_messages` (target `commit-policy`, path in the package `Cargo.toml` corrected): PASS (1 of 1) - it proves the policy function, NOT that the mounted commit path reaches it.
- The defect is reproduced natively and the laws are RED on purpose: `a_section_patch_the_diff_guard_rejects_commits_nothing_{3d,2d}` (patch-section unit tests, target `editor_app_2`; the NaN-node law was dropped because NaN serialises to a no-op). A section `area = 0` passes the command, the fixture settles `Ok`, history gains an applied row `patchSection` and the document keeps `area 0.00538` (3D demo `hea200`; 2D `chs76` etc.): exactly the unapplied committed edit.
- Where it goes: with temporary traces (removed again) the commit reaches the bundle engine `Publishing` arm with `outbound=false, open=false, diagnostic rows=0, wire=false`, so neither `advance_original_commit` nor a batch-path gate placed after diagnostics preparation sees a message, and traces in the paged one-item edit step (`CompleteOutcome`/`Complete`/`CompleteRows`) never fired. The Fatal `mutation.invariant` row never reaches the commit: it is dropped (or never produced) between the FEM `ChangeSection` diff and the diagnostic stage in this fixture. Note `retained decide` (`🔨️modules/📡️replication/🎮️mutation/🧳️retained/🦀️.rs:332`) already refuses any Error/Fatal row, so the guard row itself is probably not being produced for this payload path; next step is a trace in `decide_retained_mutation_into` and in the FEM `change-section` diff (is it called, with which candidate).
- Notices: EN+DE for `mutation.invariant|target-missing|target-referenced|target-mismatch` added to both play-app fault tables.

## 8. Item 1: display-only edit stuck on "Analysis queued"
Source changes (3D): `MountedState::step` returns `Done` for a completed state before the commit-authority cancel (a running job is still cancelled); `rebind_display_only` accepts a finished generation whose terminal receipt is absent (Validated or none), never Cancelled/Faulted. Laws (3D session lib, all PASS: 2 of 2): `a_completed_job_reports_done_after_the_document_moved_on_and_a_running_one_is_still_superseded`, `a_revision_advanced_with_an_unapplied_patch_rebinds_the_finished_generation_without_a_solve` (validated, not-yet-reported, cancelled, faulted).

Missing support built: the native host that spawns and steps the mounted visual job already existed in both apps (`pump_results_host` 3D, `pump_host` 2D); the new laws use it: `a_display_only_edit_settles_the_results_without_a_new_job_{3d,2d}` (scale edit: no spawn, caption settled; modal-count edit: spawn, settles). 3D: PASS (1 of 1, 2018 s, the modal re-solve half dominates).

Result: the live path is lawful natively, but the browser is NOT fixed. Wasm of 19:46+ (built from source of ~18:21, contains all of the above, my edits are dated 15:16): `3d.res.deformation-scale` still FAILS, `Case: dead · Analysis queued` (probe `matrix-v3/rb-probe.mjs`, `🗑️generated/rebind/p1`): scale 400 -> queued for 15 s; a second scale edit -> still queued; a modal-count edit (physics) -> solved within 5 s. So the registry is not wedged; only the display-only path never rebinds AND never spawns (caption: `current_revision` false and `result_stage` None, i.e. no generation matches the render and nothing is pending).
Suspect 1 (terminal not Validated / done before Done) is therefore not the (only) cause. Not reproducible natively with the boot document; untested natively on the live Demo document with an explicit Results-window source.

The proposed `[TRACE]` in `rebind_display_only` / `prepare_snapshot_read` (3D `🚀️session-api`) was removed again (nothing staged): it needs one wasm. Run `rb-probe.mjs` and read the console for `[TRACE] rebind`: `finished` false -> fix the missing condition; `equal=false` -> the fingerprint differs live (hash input); no `rebind` line at all -> admission is not reached (`read early-progress` repeating).

## 9. C5/C6 (coordinator question)
- C6 (`3d.res.error-caption`): with the 19:46+ wasm the refusal part passes (`refusedKept=true`, `210000000000` kept, solved `Case: dead` 15 ms after). The row still FAILS on `valid edit false` (the restore edit did not land in the harness); not the queued caption, not examined further.
- C5 (Results controls, `caption "" -> ""`): not explained by the rebind cause. Those captions are empty (not "Analysis queued") and the triage ties them to `setResultDisplay` not applying.

## 10. Browser
`r1` hit the boot-hang (183 s), `r2` booted (74 s): deformation-scale FAIL (queued), error-caption FAIL on the valid-restore only.

## 11. Housekeeping
- Builds ran in private `C:/t/re` (+ `C:/t/reb`, both deleted afterwards); all `[TRACE]` lines are removed (framework commit/bundle/paged-one-item, 3D session-api). Test helpers `dispatch_outcome` added (3D `app-2` context, 2D `context`).
- Disclosure: at about 21:30 I deleted `C:/t/rh`, `C:/t/desc` and `C:/t/wdb` to recover from a full disk (os error 112), BEFORE the 22:00 addendum said `wdb` belongs to the wasm pipeline; it may need rebuilding.
- With 8+ concurrent cargo builds each native run took 2-4 h; the 3D host law (2018 s) could be trimmed by dropping its modal re-solve half.

NOT READY: (1) display-only caption still stuck "Analysis queued" in the 19:46 wasm, not reproducible natively, needs one traced wasm; (2) the committed-but-unapplied edit is reproduced (laws red) but its gate path is not found.

# 📋️ Repair status

**2026-12-23 evening: stack A is applied and compiles natively (brep workspace, 959 crates); its tests have not run. Stack B is unapplied. Current ranked gaps: `../kernel3d-production-gaps.md`; the table below describes the patches as written and is history.**

Every entry that adjusts a result still needs `00-result-notices` wired before users see the notice; until then none of them is complete against the rule.

Open: the sweep-in-profile-plane repair does not reach the UI, whose retained straight sweep still refuses (found while writing journeys).

`96-retained-notices` covers, within allocation receipts, split/section, evaluation, sweep, STEP import, interpolate, inside-out planar volume/centroid and zero-amount features. On the retained paths the editor uses, these still refuse instead of adjusting: oversized fillet/chamfer/offset/shell/draft amounts and the face repairs (97 adds polyline, flat helix, polygon cap). Still silent: `filletVariable`, export/preview tessellation and curve overlaps; CAD STEP import discards adjustments; process3d keeps only the first imported solid (older).

**Lock files before applying:** patches 00/95 add `semio-framework-diagnostic` to three manifests, about 84 `Cargo.lock` files (list in `95-review-kernel.md`). Parent agreed: apply after the signal, then **one** `../refresh-locks.sh` run after both the 3D and the 2D stacks are in (agree with 2D who runs it); check with `cargo metadata --locked` for hub, root, `✏️s` and framework, not `stale-locks.py` alone; run `../bridge-crates.py` first if another machine's crate is missing. Agreed with 2D: 3D applies first, 2D on top, 3D runs the one refresh (2D patch 01 changes generation2d io, drawing export and drawing serializer manifests). Wait for 2D to say its stack is ready.

Apply only after the parent says the snapshot is taken. After applying 21, refresh its 5 lock files (`cargo update --workspace` per workspace, as `../refresh-locks.sh` does) and confirm each with `--locked` metadata.

**Do not run `apply-all.sh` for the draw part yet:** 2D is re-merging draw files another machine rewrote at 00:29 and rebasing its patch 02; wait for its go-ahead.

**Apply only on the parent's “apply now”** (after the component build, not on the snapshot signal): `apply-all.sh`, one lock refresh, then at once the native component check, fixing errors immediately.

Retained grant quotes (1–16 MiB per step) are unmeasured: plan and ignored native test in `GRANTS.md` / `190-grant-measurement.patch` (not in `apply-all.sh`); run after the first build serves.

`apply-all.sh` is edited by 3D only; 2D reports patch names. `generation2d-next/09-retained-export` has had its second read (2D confirmed): it stays listed. 2D `10` follows, rebased for the end of the list.

Rule (parent): an entry is **complete only when the retained path the editor uses has it**. `97-one-adjustment-step` is written (apply after 96) but covers the polyline, flat-helix and polygon-cap repairs only. Amounts and face loops are still direct-only, and its law test fails on purpose. Table per refusal entry and known differences: `97.md`. Partial patches may go in with the batch.

`97b-retained-kernel-adapter` (apply after 97): retained fillet, chamfer, offset, shell, draft and planar face now run the kernel where the certified construction cannot, so amount adjustments of entries 10, 14, 17, 18, 26, 04, 07 and face loops (12) reach the editor. Not compiled. `97c-stale-tests` (after 97b) updates the old refusal assertions and makes the flat full-turn helix one circle on both paths; neither is in `apply-all.sh`.

| Entry | Patch | State | Missing |
|---|---|---|---|
| 00 notice contract | — | in work | |
| 01 STEP length units | `01-step-length-units.patch` | written, notices unwired | wire flow, CAD, generation3d, session import; callers that cannot report still refuse unreadable units |
| 02 STEP multiple solids | `02-step-multiple-solids.patch` | **partial** | second pass `02b`, `02c` (apply after 01, 02): flow import still refuses placements/assemblies, differing units and more than 64 solids; `02d` adds flow export of compounds (apply after 01, 02, 02b, 02c, 15, 16, 16b), over 64 solids still refused |
| 09 decimate | `09-decimate-best-mesh.patch` | written | move `ratio`/`noticeEn`/`noticeDe` onto the contract |
| 12 face points | `12-face-points.patch` | **partial** | warped loops of five or more points; notices unwired; retained flow and generation3d paths still refuse |
| 15 boolean contacts | `15-boolean-contacts-coincident-spheres.patch` | **partial** | second pass `15b-whole-spheres.patch` covers two whole spheres in every position; halves, caps, hollow spheres and earlier boolean results still refuse tangential contact; touching notice unwired |
| 16 split/section misses | `16-split-plane-beside-solid.patch` | **partial** | second pass `16b` (needs 15): flow split still refuses a miss on spherical-cap stock; notices unwired |
| 21 OBJ polygons | `21-obj-polygon-refusals.patch` | **partial** | repair moved to a text step in `semio-s-artifact-procedural-3d-io-geometry`; `mesh-engine` unchanged; generation3d widget results cannot carry the notice yet, so OBJ import stays strict. **Nothing calls the repair; left out of the batch** until flow's two OBJ imports get a retained repair stage. **Lock files:** 5 `Cargo.lock` files need three `semio-framework-2d-*` lines |
| 22 large/non-uniform scale | `22-scaled-axial-extent.patch` | written | |
| 24 sampling limits | `24-sampling-limits.patch` | written, notices unwired | export, `fromBrep`, preview, `tessellate_sync`; skipped-hole case has no test |
| 25 inside-out volume | `25-inside-out-volume.patch` | written, notices unwired | volume, mass properties, centroid, engine volume query |
| 04, 07 partial faces, curved draft | `04-*`, `07-*` | **partial** | notices from `OffsetSolidJob`, `ShellJob`, `DraftJob` not emitted by engine jobs, flow or generation3d |
| 17, 18, 26 offsets | `17-*`, `18-*`, `26-*` offset | **partial** | non-convex topology changes, some torus and collapse cases, shelling hollow solids still refuse; spindle torus least checked; notices unwired. `26` needs a `semio-framework-diagnostic` line in one `Cargo.lock` |
| 10, 14, 26 blend | `10-*`, `14-*`, `26-*` | **partial** | notices unwired (fillet, chamfer, round offset); cap radius overflow, certified-box all-edge fillet, variable radius with one end zero, curved and NURBS cavities still refuse. 14: edges sharing a corner take the smaller radius along their whole length |
| 13 doubled points | `13-doubled-points.patch` | **partial** | retained polyline repaired by `97`; approximate, smooth and generation3d still refuse |
| 23 counts, helix, direction | `23-counts-helix-direction.patch` | **partial** | fractional or zero counts, sweeps over 1000 turns, helices too long even for coarse fitting still refused; `97` gives the retained path the flat helix and polygon cap, not coarsening or counts |
| 19 evaluation outside domain | `19-evaluation-adjusted.patch` | written, **hold until wired** | without the contract the five eval operators adjust silently |
| 20 curve overlaps | `20-curve-overlaps.patch` | **partial** | coincident lines and conics on the analytic path still refuse; overlap notices have no flow consumer |
| 11 curved distance | — | after the second pass | |

## 📨️ Queued after the operator groups

After groups a–d (parent): a read-only table of the generation3d and viewer3d editor commands like 2D's `retained-coverage-2d-editor.md` (typed inputs, commands declared without arguments, copy/paste, generate mode, widget limits, graph gestures the retained path refuses). Where the fault matches 2D's (patches 13/13b), fix it once in the shared flow editing code, with one agreed owner of the file.

Page large tessellation and export answers (2D's readScene shape): a smooth 200,000-triangle preview (≈8.8 MB, computed) exceeds the 8 MiB answer cap, and the user sees only “Failed” with the reason dropped (`../handle-ownership-3d.md`, section Answer cap).

## 🔁️ Follow-ups when the stack is applied

Refresh the lock files (diagnostic edges, `resvg` for the drawing import crate, `node-graph-edit`, 2D 14d dev-dependencies), regenerate the drawing record-spec JSON and the pack fixtures 2D names, repackage the draw component so `readScene` ships, then the native component check. The flow-core agent's patch for math/logic/primitive/list/dictionary/text/bim goes after 170 and 2D 15 once it names it.

At “apply now”: keep in `apply-all.sh` only patches a second agent has read (drop `183`, `184` unless their review is done; `181` needs its review). `173` also stales 35 lock files (`pack-json`, `serde_json` in preview-status).

## 🧪️ Native tests that answer the open questions, in run order

Nothing here has been compiled. Crates: `semio-framework-3d-brep-engine` unless said otherwise; run direct before retained.

| # | Question | Test names (file folder) |
|---|---|---|
| 1 | Holes: do the unproven cuts give closed solids with the reference volume? | `…_cuts_a_closed_valid_solid_on_the_direct_path` / `…_on_the_retained_path` with prefixes `two_overlapping_holes`, `a_hole_touching_a_side_face`, `a_counterbore_whose_floor_coincides_with_a_face`, `a_radial_hole_through_a_cylinder`, `a_hole_through_a_sphere`, `a_hole_whose_rim_crosses_a_fillet`, `two_holes_touching_along_a_line` (`operation-jobs/🕳️hole-contacts`) |
| 2 | Distance: bounds, stepping, seamless faces | `blossomed_pieces_start_and_end_on_the_curve`, `a_separation_search_is_stepped`, `seamless_loops_bound_the_side_on_their_left` (queries `📐️general-distance`, `🔎️analysis`) |
| 3 | Corners: tangent chain | `one_top_edge_takes_its_tangent_chain_and_keeps_the_analytic_volume`, `without_the_chain_one_edge_of_a_tangent_run_stays_refused` (`⚖️tangent-chain`) |
| 4 | Corners: unequal radii | `every_box_corner_keeps_three_different_radii`, `one_edge_with_two_radii_is_refused`, `three_radii_at_every_box_corner_are_the_same_on_the_direct_and_the_retained_path`, `a_common_ball_keeps_the_radii_and_mixed_directions_take_the_smaller_one` |
| 5 | Corners: canal face with a pole | `the_corner_face_is_the_canal_of_the_smaller_ball_at_every_box_corner`, `the_corner_face_with_its_pole_tessellates_to_a_closed_mesh`, `a_boolean_through_the_pole_keeps_the_volume` (`⚖️corner-canal`), `every_box_corner_of_three_radii_has_an_exact_torus_and_canal` (`⚖️corner-three-radii`) |
| 6 | Sheet booleans | `every_sheet_case_has_its_analytic_areas_and_reports_what_was_adjusted`, `a_sheet_refuses_the_set_operations_without_a_sensible_answer`, `a_compound_is_split_member_by_member` (`operation-jobs/🍃️sheets`) |

## 🅱️ Stack B notes

Stack A is `apply-all.sh` (frozen: rebases and compile repairs only); stack B is `apply-b.sh`, applied only once A compiles and its native tests pass. 2D reported `c1b` rebased and approved as step 1; the older "do not apply" wording on `c1`/`c3` is obsolete.

- Before publication, compare g1-m18's manifest (stdio drawing export Cargo.toml): two dev-dependencies restored or added live on 23 Dec (semio-framework-pack-json, semio-framework-2d-text-font-catalog); g1-m18 is not to be told now.

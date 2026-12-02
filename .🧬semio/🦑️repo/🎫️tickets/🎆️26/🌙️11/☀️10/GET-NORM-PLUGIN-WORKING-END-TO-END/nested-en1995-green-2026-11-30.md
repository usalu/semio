# EN 1995 workspace to green (2026-11-30)

Workspace: `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🪵️en1995`. Logs: `🗑️generated/en1995-fix/`.

Status: fixes below are applied from static analysis of the 13 runtime failures of the first scene run (`scene.out`). The final full-workspace run (`run-full.sh`, logs `full4`/`full5`) did not finish: it waited for hours in the shared scheduler queue, and `full4` was SIGKILLed after 49 min of compiling. No post-fix test result exists yet; do not read this as green.

## Compile fixes (scene lib test)

`EntityRef` has no `collection` any more (kind, id, path). Tests use `path.starts_with("cases[")`; the shadowed `handles` binding was renamed `group_handles`.

## Runtime failures and fixes

| Failure | Root cause | Fix |
| --- | --- | --- |
| `projecting_a_thousand_members_stays_interactive` (10.9 s vs 2 s) | One FE modal solve per member in `first_vertical`, although the members repeat the same inputs. | Bit-exact memo of the pure solve (`🎵️modes`), bounded at 4096 entries. Budget unchanged. |
| `a_connection_projects_layers_...` (9 vs 7) | The group also carries the splitting plane and the row shear block. | Expected members 2 + 1 + 2 + 4. |
| `focus_narrows_the_diagram_set` | `failure-modes:<conn>` is a diagram of every connection (the full list in the same file says so). | Expected list includes it. |
| `every_example_and_showcase_projection_obeys_the_scene_diagram_and_handle_laws` | `kc` markers without a 6.3.2 check were neither bound nor `reference:`. | Production: `checked_marker_id` in `📈️diagrams` (marker ids `reference:marker-y/z` when no check). |
| `the_independent_oracle_agrees` (char hull area) | The scene splits the char depth into `:char` and `:front` entities; the oracle summed only `:char`. | Oracle checks char + front area against the full formula (still exact). |
| `utilisation_colouring_follows_the_governing_check` | Owner highlighting governs by severity first, then utilisation, ignoring Info (as the EN 1993 test). | Test computes the governing check the same way and prints both ids on failure. Needs confirmation by a run. |
| `the_laminate_follows_the_layer_rows...` | The fixture alternates L/T layers; the test demanded grain 0 for all after changing one. | Test asserts per-layer grain `[0,0,0,pi/2,0]` plus thickness (stricter). |
| `every_check_of_the_spec_trace_...` | Spec-trace rows T-02..T-97 named `T-xx` as check fragments, which no check id contains (ids are `en1995.6.1.6.bending...`, `en1995.t-18.net_section...`). The scene registry and the trace must list the same 26 fragments. | `🧭️spec-trace/🔣️.json` and its generated `🦀️.rs` carry the real fragments for the 24 rows. |
| `case_law::the_dimensions_of_the_drawing_follow...`, `the_migrated_entries_draw_their_primitives` (T-94) | Catalogue rows have no `kind`; the diaphragm drew the wall (`h`) so `l_dia` drove nothing; demo had one panel. | `case_extras`: without `kind`, `l_dia` present means a flat diaphragm. Demo `n_panels = 3` (JSON source, generated `🦀️.rs`, demo-document fixture). |
| `the_declared_truss_and_bracing_details...` | The first sub-form of an assembly is the body (id = case id), so `tr:member1` cannot exist. | Test expects the body plus `member2`, `joint1`, `diagonal1`. |
| `a_two_span_taper_is_drawn_and_gripped_over_both_spans` | Catalogue cases are drawn by the shared forms, which do not draw `l` of a member; the two-span logic lives in the typed taper path. | Test rebuilt on a typed taper over a `ContinuousTwoSpan` member (`taper-1:l` writes `members[id=..].spanM`). Needs confirmation by a run. |
| `golden_scene_matches_committed_bytes` | The committed golden was empty; the harness wrote it. | Written file kept (34 KB); not yet re-reviewed hunk by hunk. |

## Open

* Full workspace run: pending (see Status). Other packages of the workspace were never reached by any run after the scene compile error.
* Items marked "needs confirmation" above.

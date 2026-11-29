# Fix round 2: gestures-tests, utilities-tests and v1 (bim)

No Rust build was run. Every edit was checked by reading the types it touches.
`E` = `✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor`.

## 1. The shared cause of the `PluginLifecycleFailure` lines (fixture `:279`)

Three different failures hide behind the same `settle the typed operation` / `acceptance driver failed` text. They do not share one cause.

| Test | Fault inside the failure | Cause |
|---|---|---|
| `history_edits_end_to_end` | `value.refusal: original report requires its installed semantic and retirement issuers` | bim installs no replay owner (below) |
| `conflict_history_edits_end_to_end` | `document archive replacement failed its initializer leg ... initialization requires its original installed native semantic producer` | same |
| `a_wall_is_typed_through_the_entry_field...` (`engagementInput`), `two_plan_windows_keep_their_own_storey...` (`setView`) | `interactive-job.publication-stalled: advanced 4096 publication units without moving its ladder: waiting on the turn grant cannot fund one receiving step [0, 1040938, 1999946]` | not resolved, see section 5 |

### Fixed: bim never installed the replay owners (history_edits, conflict_history)
`DocumentStoreOwners.replay_preparation` is `None` unless the app installs `cold_replay_document_store_owners`. The default `bounded_artifact_store_owners` leaves it empty. Two framework sites then refuse:
- `🏪️store/🏗️initialization/🔁️replay/🧬️native/🦀️.rs:99` (archive load of a document with history): `UnsupportedOwner ... native semantic producer`.
- `🏪️store/⚙️engine/🔭️derived-replay/🔭️history-preview/🦀️.rs:285` (the report replay of history edits).

The framework is correct: an app whose documents carry history opts in, as `trinity/rewriting` does (`document_store_owners_source_demands` and `build_document_store_owners` with `semio_plugin::cold_replay_document_store_owners`). bim already uses cold semantics for its document store (`cold_mutation_apply_preparation_factory`), and `ModelMutation` meets every bound (`OpBinary`, `OpText`, `ColdMutation`, `ArtifactCanonicalJsonTree`, `RetireOwned`).
Fix: `E/🖥️play-app/🦀️.rs`, in `impl ArtifactEditor for BimModelApp`, after `DOCUMENT_SCHEMA`: added `document_store_owners_source_demands` (calls `cold_replay_document_store_owners_source_demands`) and `build_document_store_owners` (calls `cold_replay_document_store_owners`).
This also belongs to the same cause as the committed `v1` failure `none of the 0 committed and 0 derived editable case(s) ... exercises a history edit end to end` seen in cycle 52.

## 2. Assertion failures: code or expectation

| Test | Verdict | Fix |
|---|---|---|
| `chrome ... each_window_kind_gets_its_own_measures` | expectation stale. `schedule_measures` always offers the `bim.measure.schedule.shown` select (the schedule picker). Code is the authority. | test asserts the id list `["bim.measure.schedule.shown"]` (`🎛️chrome/🧪️tests/🔬️unit/🦀️.rs`) |
| `duplicate ... reflection_of_a_point` | expectation too strict. `reflect([1,4],[0,0],[1,1])` is `[3.999999999999999, 0.9999999999999991]`, a float result. | assertions use the plane's own `same` (1e-6 m coincidence). `🧵️gestures/👯️duplicate/🧪️tests/🔬️unit/🦀️.rs` |
| `reshape ... align_sets_the_selection...` | expectation wrong. The pointer `(7.9, 3.0)` is exactly on the middle line `y = 3`, so `(Y, Center, 3.0)` is the nearest line, as the doc comment says. | pointer is now `(7.9, 1.0)`, where `(X, Max, 8.0)` is nearest. `✂️reshape/🧪️tests/🔬️unit/🦀️.rs` |
| `reshape ... split_parts_a_beam_where_it_is_pressed`, `split_cuts_a_slab...`, and the `split` rows of `every_modify_gesture_previews_live...` (`[0]`) | code wrong. The split tool picked through the plan linework, which draws a beam as an outline (width 20 cm) and a slab below the cut as an edge only: a press on the axis of the beam or inside the slab hit nothing (pick reach is 8 cm from a stroke). | new `member_at` in `✂️reshape/🦀️.rs` (`ring_holds` helper): the plan pick when it is a beam or slab, else the beam whose axis is within reach, else the slab whose boundary holds the pointer (holes excluded). Used by `split` and `split_marks`. The plan pick is unchanged, so selection elsewhere is unaffected. |
| `place ... the_turn_runs_the_oracle_summed_replay` (`45.0000000345`) and `twenty_four_turns...` (`5e-9`) | code wrong. `normalized` rounded to 1e-9 rad on every turn, so the rounding error accumulated (24 x 2e-10 = 5e-9) and 3 turns were off by 2e-8 degrees. The third assertion `normalized(-pi/2) == 3*pi/2` could not hold either. | `normalized` is now `rem_euclid(TAU)` with only the dust within 1e-9 of 0 or TAU snapped to `0.0`; every other angle stays exact. `🧵️gestures/🪑️place/🦀️.rs`. `clean` stays for lengths and elevations. |
| `utilities::every_utility_of_the_registry_arms_a_tool_that_owns_a_gesture` (`column-tilt`) | expectation stale. Tilt, curtain-grid and curtain-cell show marks only over a column or a curtain wall (like `window`, `door`, `trim`). Without a hit there is no preview by design. | the three ids are added to the exemption list. `🧵️gestures/🧪️tests/🔬️unit/🦀️.rs` |
| `gestures::the_hotkeys_cover...` | expectation stale. `GESTURE_KEYBINDINGS` also holds the nine keyboard-cursor keys (`mod+arrow...`, `mod+enter`). | test asserts the full table. same file |
| `utilities::the_windows_accept_their_tools_and_the_schedule_none` | expectation stale. The section accepts select plus `curtain-grid` and `curtain-cell` (`PLAN_WORLD_SECTION`); the last assertion (all are `select`) contradicted that. | asserts the exact sorted list `["curtain-cell", "curtain-grid", "select"]`, removed the contradicting line. `🪛️utilities/🧪️tests/🔬️unit/🦀️.rs` |
| `overrides ... every_row_is_labelled_in_both_languages` and `the_panel_rows_offer...` (`ui.fixed-capacity`, `ui-node-list.admission`) | code wrong. One panel section is a `UiFixedList` of 32 rows. The table family has 16 parameters at 2 rows each (value, input), so one override (`+ reset` row) makes 33 rows and the production panel faults for any component of a family with 16 or more parameters. The `UI arena descendants remain borrowed` line is only the fixture drop after that panic. | `overrides::render_rows` replaced by `render_sections` (whole parameters packed into sections of at most `SECTION_ROWS` = 16 rows) plus `section_id` (`...overrides`, `...overrides.2`, ...). `📌️panels/🔍️properties/🦀️.rs` renders one section per group; the test builds the same sections. `🎚️overrides/🦀️.rs`, its test and `🔍️properties/🦀️.rs`. Row ids are unchanged. |

## 3. Stack of `bim-gesture-app`
Evidence: cycle 52 aborted with `thread 'bim-gesture-app' has overflowed its stack` at 8 MiB; cycle 54 (32 MiB) has no stack overflow, and every other test of the file passes. So the change is needed; I could not find recursion by reading (round 1 found none either), the frames are the unoptimised app construction. Kept at 32 MiB, as a documented constant `MOUNTED_APP_STACK_BYTES` (no env knob any more); the `debug_stack_probe` test and `BIM_STACK_MB` / `BIM_PHASE` are removed. `E/🧵️gestures/🧪️tests/🧷️app/🦀️.rs`.
Note: `two_plan_windows...` (`E/🧪️tests/🔬️unit/🦀️.rs:365`) still runs on 8 MiB; if a cycle shows a stack overflow there, raise it the same way. It has not overflowed.

## 4. Failures from the list that I did not touch
`v1` `completeness ... Remove property Pset.Load`, `unit_tests::the_schedule_lists_the_walls...` and `examples::house ... attached attic walls` are in the group of the other agent (`fix2-model.md`).

## 5. Not resolved: `publication-stalled` for `engagementInput` and `setView`
Both operations fail identically: the pump ends 4096 host turns in a row with `waiting on the turn grant cannot fund one receiving step (items, copy bytes, fuel) [0, 1040938, 1999946]` (`📬️typed-operation-unit/🦀️.rs:178`).
What the numbers say: the quote has 0 items while copy bytes (1,040,938 of 1 MiB) and fuel (1,999,946 of 2,000,000) are almost untouched. The mounted policy turn is 64 items, so every turn spends about 54 one-item units (54 fuel) without the ladder moving, until `phase items - scope headroom` is 0; the next turn starts again. The failing operations are exactly those that publish the presence lane (`engagementInput`: presence plus window transient) or the window config lane (`setView`); no bim test that passes publishes either through the mounted fixture (the passing gesture tests write the artifact, the window transient and interaction lanes only). The cause is therefore in the publication of one of those lanes, not in bim command code. I did not find the unit that burns an item per turn without a checkpoint change by reading; the framework files involved are being edited live by a peer right now (`mounted-run-and-pump` and `child-operation-unit` carry fresh `[DEBUG] pt12` / "ran no funded step and named no cause" instrumentation), so I made no framework edit.
Candidates for round 3, in order: (1) the presence preparation (`bounded_transient_preparation_factory` is used for `BimPresence`; documents use the cold route, `cold_transient_preparation_factory` exists and satisfies the bounds of `BimPresenceMutation`: try it only if the peer's instrumentation points at presence); (2) the window-config store batch (`admit_store_batch` at `typed-operation-unit:190`). Reading the `[DEBUG]` output of the next cycle for `engagementInput` will name the unit.

## Files
Updated: `E/🎛️chrome/🧪️tests/🔬️unit/🦀️.rs`, `E/🧵️gestures/👯️duplicate/🧪️tests/🔬️unit/🦀️.rs`, `E/🧵️gestures/✂️reshape/🦀️.rs`, `E/🧵️gestures/✂️reshape/🧪️tests/🔬️unit/🦀️.rs`, `E/🧵️gestures/🪑️place/🦀️.rs`, `E/🧵️gestures/🧪️tests/🔬️unit/🦀️.rs`, `E/🧵️gestures/🧪️tests/🧷️app/🦀️.rs`, `E/🪛️utilities/🧪️tests/🔬️unit/🦀️.rs`, `E/📌️panels/🔍️properties/🦀️.rs`, `E/📌️panels/🔍️properties/🎚️overrides/🦀️.rs`, `E/📌️panels/🔍️properties/🎚️overrides/🧪️tests/🔬️unit/🦀️.rs`, `E/🖥️play-app/🦀️.rs`.
Created/removed: none (the `debug_stack_probe` test was removed from the app test file).

## Bless list
None from this group.

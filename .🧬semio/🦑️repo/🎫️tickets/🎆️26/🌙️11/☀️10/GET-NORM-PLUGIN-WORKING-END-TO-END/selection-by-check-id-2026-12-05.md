# Norm Results-window selection by stable check id (2026-12-05)

Replaces `selectedCheckIndex` (index into whichever `report.checks` the producer happened to hold) with `selectedCheckId: string` (for example `en1992-4.interaction.anc-1`), resolved by every consumer against its own report. See the verdict section at the end for what has been compiled and run.

## Design

- Config: `NormResultsWindowConfig.selected_check_id: Option<String>` (JSON `selectedCheckId`, optional string, `x-semio-state: windowConfig`). No bounds in the schema, matching what the Rust record enforces.
- Mutation: `ChangeSelectedCheckId { id: Option<String> }` (directory, `semanticKind`, text opcode and aggregate variant renamed from `change-selected-check-index`; binary tag 0 unchanged). `None` clears the selection. Diff/inverse/apply laws keep their shape; the no-op warning now says "Selected check id is already this value."
- Command: `setSelectedCheckIndex` is now `setSelectedCheckId` in all 15 standard editors (`SetSelectedCheckId { id: Option<String> }`, DSL keyword `selected-check` unchanged), in the shared tool/action id lists, the retained dispositions fixture, the hub component manifests and the browser-route fixtures and driver.
- Producers now emit the id: Outliner `Select` (`governing_check_id`, was `governing_check_index`), Checks-window row activation, context-menu Focus check, touch-menu Focus check (`TouchMenuEntry.check: Option<String>`, `publish_host_focus`/`host_focus` carry the id), check-parameters override jump. The context menu additionally takes a `check_id` closure that maps a checks-window row index (parsed from the DOM id `norm-checks-check-N`) to the id of that check in the producing report.
- Consumers resolve by id against their own report: `check_position(report, id)` (new, in the selection mirror) feeds `LiveView::{new, within, with_lanes}` (now `check_id: Option<&str>`); `live_check_focus_effects` takes the id; the ephemeral view lane keeps its in-process index (`LaneEvent::ViewCheck(Option<u32>)`), and the selection command derives that event by resolving the id against the paint report in `live_ephemeral`.
- `render_inspection(report, selected_check_id: Option<&str>, ...)`: id found shows that check; no id shows the first check; id absent from a non-empty report shows the explicit "Selected check not available" / "Ausgewählter Nachweis nicht verfügbar" row with the offending id; empty report shows "No checks". The editors pass `LiveView::inspected_check()`: the resolved selection's check id, else the stored config id, so an id the report no longer holds still reaches the inspection and is reported instead of silently showing check 1.
- Not changed: the ephemeral `ViewLane.check` index and the stepping shortcuts (in-process, resolved against the same report in the same turn); the Checks window DOM row ids `norm-checks-check-{index}`.

## Verdicts

Edit set complete (about 135 files, one pass, tree consistent by inspection). Nothing is compiled or run yet: the host scheduler held 7 running and 15 queued jobs (waits of 1 to 2.5 hours each); `repo cargo ... -- check --workspace --all-targets` over the norm workspace is queued at position 16 (log: scratchpad `check-id/check-norm.log`). A first probe job was cancelled to avoid a second queue slot.

Open items, in order:
1. `repo cargo ... -- check --workspace --all-targets` (queued), then `test` of `semio-s-plugin-norm-results-config`, `semio-s-plugin-norm-app-surface` and the 15 `*-editor` unit tests.
2. `repo ./📜️script.ts schema twins check --under <results config>` was started (blocked on capacity); the config dir is owned by the parsers projection, so graphql, proto and TS twins were edited by hand and must be confirmed by that gate. Then `repo ./📜️script.ts schema generate` to refresh `schema-catalog.json`, `schema-catalog.md` and `schema-document-index.json` (they still name `change-selected-check-index` and old hashes).
3. Unverified by execution: the wire fixtures. Binary rows and the 12 hex baselines (`01000102633201000600` for `Some("c2")`) were derived from the pack encoder source (format, tag, symbol table, field count, field id, `TAG_STR` 6, symbol index), not blessed from a run. Text rows assume the quoted form `id="..."`. If a test disagrees, correct the fixture from the actual encoder output.
4. TS: `window-ownership` test and the hub `rust-package-commands` oracles (rewritten text and byte oracles) have not run.

## Progress log (2026-12-06)

- Verified green: norm-workspace `cargo check --workspace --all-targets` (shared crates only; each of the 15 standards is its own Cargo workspace and was not covered); `semio-s-plugin-norm-results-config` (5 unit + 2 `config_mutation` fixture tests: the derived binary and text rows were accepted unchanged); `semio-s-plugin-norm-app-surface` (48 unit); EN 1990 editor (33 + 51 tests, including `optional_field_rows_keep_their_pinned_wire_bytes`, so `01000102633201000600` is the real encoding of `Some("c2")`). `schema generate` refreshed `schema-catalog.json/.md` and `schema-document-index.json`.
- Defect found by the DIN 18599 run and fixed: 13 per-standard inspection panel unit tests (`an_out_of_range_selected_index_falls_back_to_the_first_check`) pinned the old silent fallback and passed an integer. They are now `an_absent_selected_check_id_reports_the_unavailable_selection` (absent id shows "Selected check not available" for a non-empty report, equals the no-selection render for an empty one). EN 1990 had no such test.
- Not mine: two framework in-flight breakages hit runs (E0432 on `drive_framework_reserved_registry_job_renewing`, E0063 missing `retiring` field); both settled upstream.
- Status of the other 14 editors: see the final verdict message; EN 1992 finished 25 passed / 1 failed / 1 ignored, analysed below.

## EN 1992 live-acceptance failure: `WorkLimit "original Source clock declined new construction"`

Test: `live_acceptance::every_editor_action_is_reachable_by_touch_a_list_a_long_press_menu_and_nudge_buttons_in_both_languages` (macro in `app-surface/🧪️tests/🔬️live-acceptance/🦀️.rs`), which projects the touch menu per locale and many per-entity trees through `project_and_retire_fixture_tree` inside one `law_ui_arena()` scope. The selection change only touches its `touch_menu(..., Some("c0".into()))` argument; the same macro passed for EN 1990.

Cause (static reading, no run):
- The refusal is raised in `🛬️receiving/🎟️native-turn::grant_construction` when `OriginalSourceClock::allows` (`🕰️clock-identity-and-budget/⏱️recorded/📦️source`) is false. `allows` is false for: turn fuel 0, a prior refusal, a transferred/failed decision, or a recorded deadline decision that is not `Some(false)` (deadline passed).
- The Source's host clock is always `OriginalSystemClock` (`⏱️context/🎟️source/🦀️.rs:74`), which reads the real `std::time::Instant` (`⏱️recorded/🧭️monotonic`). The fixture's `fn clock()->Some(1)` in `🖱️ui/🧬️contract/🌱️values/🧪️fixture` is only the caller-level stride clock; it does not feed the Source clock.
- The scope deadline `SCOPE_DEADLINE_MICROS = 600_000_000` (600 s wall time from arena admission, documented as "must outlast the slowest law on a loaded host") is therefore a real wall-clock budget. A law that takes more than 600 s of wall time on a loaded host (swap 8 GB, load 15 while the 15 standards compiled and tested concurrently; the EN 1990 test binary itself needed 763 s in total) is refused construction. It is NOT a deterministic count of constructions per turn.

Verdict: wall-time dependent, so non-deterministic by construction.

Prepared fix (not applied: it lives in shared framework crates another agent is editing, and a rebuild plus rerun takes hours; needs the coordinator's go):
1. Give the fixture a deterministic Source clock: add an `OriginalHostClockProducer` over a logical clock (reading = the fixture's own `clock` fn plus a per-read tick) and let `OriginalJobFixtureCaller::admit` select it, so `⏱️context/🎟️source` builds `OriginalHostClock::new(.., LogicalClock)` for fixture Sources instead of `OriginalSystemClock`. Production Sources keep the real monotonic clock.
2. Replace the 600 s wall constant by a budget derived from the declared workload: the fixture caller already takes `business_fuel` (1_000_000_000); the deadline should be a logical-tick count sized as `ticks = declared_turns` (scope turn count bound), so a law exceeds it only by doing more turns than declared.
3. Keep EN 1992 as the first rerun once resumed; until the fix exists, a rerun on an idle host is expected to pass, which would confirm the load dependence.

## Fixture Source clock made logical (approved fix, applied 2026-12-06, unverified until built)

Changes (framework, shared; production Sources are untouched and keep `OriginalSystemClock` on `std::time::Instant`):
- `🧵️job/🕰️clock-identity-and-budget/⏱️recorded/🦀️.rs`: `OriginalSystemClock` gains an optional logical tick source (`OriginalSystemClock::logical(issuer, now)`); readings are ticks of `now` elapsed since its first reading, never the operating system. `new` is unchanged.
- `🧵️job/⏱️context/🎟️source/🦀️.rs`: `SourceRoots` carries `logical_clock`; `admit_system_clock` builds the logical clock when it is set. `🏭️admission/🦀️.rs`: `OriginalCallerSourceAdmission::with_logical_clock(now)` sets it before the roots are sealed.
- `🧵️job/⏱️context/🧪️testing/🎟️caller/🦀️.rs`: `OriginalJobFixtureCaller::admit` binds its own `clock` to the Source clock (`with_logical_clock(clock)`), so every fixture Source counts the fixture's ticks. Fixtures that pass `default_now_us` (about 43 call sites) keep real-time semantics because their caller clock is real time; constant-clock fixtures (the vast majority) are now frozen and cannot expire. `bank_source_parent` is unchanged.
- `🖱️ui/🧬️contract/🌱️values/🧪️fixture/🦀️.rs`: the 600 s wall constant `SCOPE_DEADLINE_MICROS` is replaced by `SCOPE_DEADLINE_TICKS = u32::MAX` ticks of the frozen fixture clock; a scope's finite ceiling is its fuel and retained stock. The production 600 s semantics are not touched (the 600 s was fixture-only).
- Tests added in `⏱️recorded/🧪️tests/🦀️.rs`: `a_logical_source_clock_cannot_be_expired_by_wall_time` (a one-tick deadline survives a real 50 ms sleep; both readings are 0) and `a_logical_source_clock_expires_exactly_on_its_own_ticks` (expiry at exactly the declared tick).

Verification queued behind the release throttle: `repo cargo ... -- test -p semio-framework-job-recorded-clock -p semio-framework-job-context -p semio-framework-job-testing-caller -p semio-ui-contract-values`, then EN 1992 first, then the other standards. Risk to watch: a fixture whose test expects the Source deadline to follow real time with a constant caller clock would now not expire; none is known.

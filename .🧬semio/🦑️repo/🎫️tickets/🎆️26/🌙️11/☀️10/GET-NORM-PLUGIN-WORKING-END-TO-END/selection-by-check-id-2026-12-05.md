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

# CAD text property audit

## Case-only text changes silently disappear

The Properties panel exposes TEXT content as `value` in `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/🔟ac1024/🪆️subsets/✳️any/✏️editor/📌️panels/🦀️.rs` (line 348). Its `set-selection-property` handler in `✏️editor/🕹️interaction/🎬️commands/🦀️.rs` (lines 238–249) first calls `unchanged`, which compares every field case-insensitively and trims the submitted value (lines 55–58). Select a TEXT entity containing `Room`, enter `ROOM` in Properties, and commit: the command returns an empty outcome, leaving `Room` unchanged. The same issue affects dimension text overrides. Leading/trailing whitespace changes are likewise silently ignored when their trimmed value matches.

Additionally, the same handler treats every value beginning with `*` as a mixed-value placeholder and treats empty TEXT content as untouched (lines 43–45, 241), so legitimate content such as `*NOTE` cannot be entered through Properties.

Add a language-neutral interaction fixture that commits `Room → ROOM`, `Room → *NOTE`, `Room → empty`, and a case-only dimension override, asserting actual entity content and undo/redo. Check the resulting TEXT and dimension strings through an independent DWG reader after save and reopen. Mixed-field state should be represented separately from user-entered strings; compare actual text exactly. Findings are source-derived; no desktop reproduction or test was run.

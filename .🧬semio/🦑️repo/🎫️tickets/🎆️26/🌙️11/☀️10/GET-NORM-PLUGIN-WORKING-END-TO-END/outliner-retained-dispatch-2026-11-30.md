# Outliner retained dispatch: root cause and fix (2026-11-30)

## Symptom
`unit_tests::retained_command_dispositions_match_the_language_neutral_oracle` (DIN 16798 editor `integration`) panicked with `window norm-din16798-outliner must dispatch setField`.

## Root cause
Neither the outliner nor `window_kind_actions` regressed. The shared layer had already split the editor tool surface:

- `NORM_EDITOR_ACTION_IDS` (window actions: `setSelectedCheckIndex`, `setFields`, `previewRemedy`, `clearPreview`, `viewportAct`, `copyEntities`)
- `NORM_EDITOR_COMMAND_IDS` (whole-artifact commands: `setField`, `insertItem`, `removeItem`, `applyRemedy`, ...), which the same test's second loop pins as "a command and never an action" (added in fa8a184f7cbd / a3fa1c8d2c77 era).

`NORM_RETAINED_TOOL_IDS` remains the retained-route list in the oracle fixture (`retained-command-dispositions/json`, 5 routes) and is checked by `retained_disposition_oracle::assert_fixture`; it is not a per-window action list. `setField`, `insertItem`, `removeItem` and `applyRemedy` are in both lists, so the first loop (every window must dispatch every retained id as an action) contradicts the second loop (they are commands, never actions). Eleven families were already migrated to iterate `NORM_EDITOR_ACTION_IDS` in the first loop. DIN 16798 and VDI 3805 still iterated `NORM_RETAINED_TOOL_IDS`, a stale assertion. Property edits from the outliner are real interactions, but they dispatch as app commands (`setField`/`insertItem`/`removeItem`), resolved by `resolve_declared_command_address`, not as window actions. The framework rule (`window_kind_actions`: own roster, then unclaimed app actions) is unchanged and correct.

## Fix
The window-action loop and its count assertion now use the shared `NORM_EDITOR_ACTION_IDS`, identical to ISO 16757 and the other families. The oracle fixture, the constants, the outliner and the framework are untouched; no assertion was weakened (the command loop still enforces the four mutating ids as commands).

Changed files:
- `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs`
- `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs`

## Family audit
13 files contain the test. Only DIN 16798 and VDI 3805 used `NORM_RETAINED_TOOL_IDS`; the other eleven (EN 1990-1999, DIN 18599, ISO 16757) already use `NORM_EDITOR_ACTION_IDS`.

## Results
See the section below, filled from `🗑️generated/outliner-fix/*.out`.

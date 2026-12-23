# Integration 5: integration-4 plus data validation and conditional formatting, 2026-12-22

Stage `Z/integration-5` (`tree/`, `base/`, `stage.json`). Not landed. `Z/integration-4` and the feature stages were not edited.
**No Rust was compiled or run, no `tsc`, no DOM test, no browser.** `B` = XLSX base subset, `E` = `B/✏️editor`.

## Merge

`Z/rules` three-way against `rules/base` (fill-notes, integration-2, styles-2; the two cell-rules test files against integration-2). Textual
conflicts: table kit, data grid, grid view, data window and its test, cell appearance, clipboard (7). `registration.md` applied, editor and viewer
main windows, Strict and Transitional included. Binary tag 40 (`set-sheet-rules`), command opcode 18 (`Rules`).

Not followed: registration 4f/9 second half (no rule ids in `bounded_native_editing_editor!`; they have their own factory, as in integration-4).
Changed against the registration: the proto carries the two rule lists as `optional XlsxRuleNodes`; `cell_prompt` takes the session locale;
the fill no longer repeats integration-4's missing `refused` closure (the rules stage had written the same compile error again).

## Connected

| Topic | Now |
|---|---|
| Rules follow cells | Fill, paste (copy, tiled, cut) through `written::follow_rules`; sort leaves them; insert and delete by `line_edit` (unchanged, read only) |
| Protection | A protected sheet keeps its rules: nothing is added to it and nothing stripped from it by a cut of unlocked cells; rule commands refuse |
| One undo step | Every gesture is one `Emit`, cut plus paste included |
| Style table | Painted cells stay below the same 256 styles and 32 KiB; past them a cell now keeps its own style (`plain_style`) instead of the default look |
| Style ids | Cell-style ids are clamped below `DECORATED` (2^31), where rule ids start |
| Confirmation | The dialog stores the draft the command carried, so a confirmed date or percentage keeps its number format |
| Lists | `50%` or a date in a literal list matches the typed number; range lists offer dates and percentages as their source shows them when that round-trips |
| Calculated columns | A formula with structured references is lowered before validation evaluates it (before: it was accepted unchecked) |

## Decisions

- **Cut is deferred**, as in Excel: `cut_operations` is gone from all three editors, the paste of a cut clears the source, writes, moves
  references, notes, formats and rules in one gesture. A source changed since the cut, or a cut from another open document (`home` in the
  packet), pastes as a copy. There is no marching-ants mark and no notice: after Ctrl/Cmd+X the cells stay visible until the paste.
- **A follow-up that fails to apply refuses the whole gesture** (`stdio.xlsx.follow-up-refused`, en/de), for every writing gesture. A table
  resize that the planner itself refuses still leaves the table as it is, as after typed entry.
- **German Mac:** insert rows also `mod+alt+]` (the `+` key), delete rows also `mod+alt+/` (the `-` key).
- **One preview per gesture:** `write_moved` holds one `Cow<XlsxSnapshot>`; inherited formats, typed and copied formats, table growth,
  calculated columns, annotations and rules append to it. The replays in `written`, the clipboard's two extra snapshot clones and the
  inherited-format replay are gone. Recalculation and `data::tables::resized` (only when a table grows) still copy.
- Table growth no longer appends the calculated fills twice.

## Checks

rustfmt parses the 46 `.rs` files that differ from integration-4; 9 changed `.ts`/`.tsx` transpile; changed JSON parses; the three oracles
(rules 22 cases, transfer 5, written) pass. New or changed laws are unrun: `E/📋️clipboard` (deferred cut, one undo, foreign cut),
`E/🛡️cell-rules` (`listNumbers`), `E/🖌️fill` (signature), window-scope (German keys). No law yet for: protected destination of a rule
transfer, `plain_style`, choice formatting, lowering in validation, the follow-up refusal.

## Remaining doubts

| Where | Doubt |
|---|---|
| `E/📋️clipboard/🦀️.rs:493-640` | `plan_moved` now works on a borrowed `Cow`; `write_moved` takes `vacated` and a `follow` closure. Borrow and closure signatures unchecked. |
| `E/📋️clipboard/🦀️.rs:865-980` | Deferred cut: move detection compares packet values; volatile formulas compare by expression. A cut of only empty cells over an equally empty range in the same document moves references. |
| `E/📋️clipboard/🦀️.rs` `cut` | Now only the laws call it (the paste uses the same clearing through `vacated`). Its laws should be rewritten as paste laws and the function removed. |
| `E/✍️written/🦀️.rs` | Rewritten on `Cow`; order of rule mutations is now before recalculation (was after the paste's recalculation). |
| `E/🎮️commands/🦀️.rs`, `E/🚦️rules/*` | The rules stage's own Rust was never compiled; only its merge points were reviewed. |
| `E/🛡️cell-rules/🦀️.rs` | Choices take the number format of the first source cell only. Validation is checked for the typed cell, not for the rows a calculated column fills (Excel does the same). |
| `E/🚦️rules/decorate.rs`, table kit | A colour scale over a full window can exceed 256 styles; those cells show unpainted. |
| Tiled paste over a filtered selection | Rules cover the hidden rows of the selection too. |
| Grid view | Fill handle, filters, styles, drop-down and icons were never run together. |
| `T` browser journeys | Any journey expecting Ctrl/Cmd+X to empty cells at once must paste first. |

Cargo and test targets: those of integration-4.md and slice-rules.md.

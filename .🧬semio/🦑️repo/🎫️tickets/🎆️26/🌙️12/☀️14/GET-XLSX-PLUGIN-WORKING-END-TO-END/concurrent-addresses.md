# Concurrent XLSX edits: what an edit names and depends on (design, 2026-12-22)

Binding condition: the shared note `edit-condition-agreed.md`. Nothing is compiled. Stage `Z/xlsx-multi-user`; split and
signatures: the contract `address-contract.md` handed to both halves. `B` = xlsx base subset.

## Rule
| Matter | Rule |
|---|---|
| Name of a cell | worksheet part, row line id, column line id. A line is "original line n" or "line k of insert step s" |
| Where lines are | ordered steps per worksheet part (insert, delete, reorder) in the snapshot, never in the file (`🪜️line-identity`) |
| Condition | only what the edit replaces: cell content, one token per batch, old values of the changed format attributes, the replaced object |
| Formulas in payloads | references named by line ids (`name_xlsx_formula`), placed at apply |
| Results | never refuse; author's result stored if formula and inputs hold, else removed and shown calculated |
| Partly sorted range | a cell beside it stays where it is: that is what sorting a part of the rows means |
| Undo | the store folds again without the edit, so its steps and results go by themselves |

## Attacks on the proposal
| Case | Outcome |
|---|---|
| Undo of an insert others typed under / into | typing follows its line back / refused with message (the line is gone) |
| Undo of a sort others typed into | the value follows its record back |
| Two identical inserts at one place | both kept, in fold order; step ids differ (minted from the author's admission, `AppOperationContext::entity_id`) |
| Delete against insert | a row inserted inside a deleted block survives; an insert whose anchor line is deleted is refused |
| Delete against typing | the later one is told: area condition of the delete, or the line is gone |
| Sort against insert inside the range | the sort permutes its own lines; the new row stays |
| Sort against sort | both apply; the later order shows |
| Export and reopen | steps are not exported; a reopened file has only original lines, no migration |
| Checkpoints, late joiner | steps are part of the snapshot |
| Sheet removed / duplicated | steps go with the part; the hand-applied inverse restores them (`InsertSheet.lines`); a copy starts without steps |

## Flaws found by the model, and their handling
| Flaw | Handling |
|---|---|
| A formula typed while a row is inserted sums the wrong rows | named references |
| A row delete leaves a stored result in a formula that lost lines | the delete leaf removes it |
| Table growth refuses the second typist under a table | growth is a no-op when the table already reaches the line |
| A result over an input without stored result would match again over other values | `inputs_revision` must be `None` or distinct then (speed) |
| A content revision of a formula hashes positions, so typing over a formula is refused after an unrelated insert | named variant of `cell_content_revision` (speed) |
| 50,000 dependents do not fit one batch (about 7 MB as JSON, 1.5 MB packed; 256 KiB allowed) | byte budget for carried results, nearest first; the rest is removed and calculated for display; law in the settle half |

## Line steps grow
| History on 100,000 rows: 1,000 inserts and 50 sorts | Runs | Memory | JSON |
|---|---|---|---|
| each sort moves 0.1 % of the rows | 10,902 | 0.1 MB | 0.3 MB |
| each sort moves every row | 5,001,009 | 40 MB | 120 MB |

Steps are never dropped in this version (a client that was offline may name any line). Composing adjacent sorts bounds it; follow-up.

## Loss of typing into different cells (two people, one gesture every 2 s)
| One-way delay | 100 ms | 300 ms | 1 s |
|---|---|---|---|
| Before (model of today's addresses) | 5.0 % | 14.8 % | 43.7 % |
| With this rule (model; law `typing_into_different_cells_loses_nothing_at_any_delay`) | 0 % | 0 % | 0 % |

## What remains
| Item | Note |
|---|---|
| Undo can drop another person's later overwrite of the same cell | they are told; row kept as `defect` |
| Undo after a refused edit does nothing visible | fixed in the store (part A); adapt the row then |
| Composition of adjacent sorts | follow-up |
| A guard for the wrong-record case before line ids land | not built; line ids replace it |

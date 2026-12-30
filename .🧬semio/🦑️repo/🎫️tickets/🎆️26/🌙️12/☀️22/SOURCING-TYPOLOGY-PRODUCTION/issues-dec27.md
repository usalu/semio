# 🚩️ Issue alarms and issue names (agent `issues`, 27 December)

## Defects
| # | Severity | Defect | Cause | State |
|---|---|---|---|---|
| 1 | high | 28 of 31 steel presets show "Warning: yieldDrop: A value it needs is unknown." | the engine raised `unknown-dependency` for every value that waits for an unset property (`🎚️values` resolve) | fixed in engine |
| 2 | high | issues name raw identifiers | `🔎️details/🦀️.rs` and `🔁️transfer/🦀️.rs` printed `issue.subject`; `geometry_cache::blocked` passed it on | fixed, Rust app part uncompiled |
| 3 | medium | a solid finding attached to a field row of the same id (steel has solid `web` and derived `web`) | rows matched `issue.subject` | fixed: rows match `issue.about` |
| 4 | medium | Rust, TypeScript and oracle worded issues differently, TypeScript added backticked names | two message tables | fixed: one sentence per code, pinned by the conformance vectors |

## Contract
`Issue {code, subject, severity, about, name, message}` and `needs {name: [fields]}` in the evaluation result; readings in `🧪️tests/🧫️fixtures/README.md` of the typology module.

## Decisions
- No default steel grade. The value stays unknown; its row says "Not known: set Steel grade." / "Nicht bekannt: Stahlsorte angeben."
- A given formula that waits for an unset field keeps its warning (the user touched it).
- A solid that cannot be built keeps its warning, named by the solid label.
- Rules have no label: a violated rule is its own sentence; a rule that cannot be checked is named by what it reads.
- TypeScript's detail sentences ("`x` has no value.", degenerate-solid details) are removed; Rust never had them.

## Build tree S26 (supersedes the shared-tree edits)
All of the above is reapplied in `/Users/ueli/t/s26`. Take S26 for these files; the shared-tree versions edited earlier are superseded.

## Further defects from `explore-dec27.md` (row 5 and 7)
| Severity | Defect | Cause | State |
|---|---|---|---|
| high | History shows `Change "length" of "wood-beams-gl24h-100x400"` | 14 mutation labels print ids | fixed, Rust uncompiled: `history_object_label`, `history_field_label` in the catalog crate |
| high | German History has `Set Locale` | the note carried the label resolved in the language just left | fixed: built-in OS commands are labelled from their chrome key in every language |
| medium | Typing 99 where 3 are available sets 3 silently | the React Table stepper clamps before dispatch | fixed: the cell says why ("3 is the most possible here, so 3 was set.") |

Limits: a mutation label sees only the mutation, so a renamed stocked object reads by its preset name, an object of a module that is not shipped reads "an object", and an imported one "<module> (import N)". The limit sentence is domain-neutral (no "available": the Stepper cell has no reason field); its placement below the cell was not looked at in a browser.

## Verified (in S26)
- Typology `bun test`: 138 pass, 0 fail. Python oracle: 105 vectors regenerated; all 10 extension case files 0 differ.
- Display-text and history-names Python oracles agree.
- Renderer vitest `table-host`: 39 pass (red before the fix). `chrome-history-locale`: passes (red before the fix).
- Rust: `rustfmt` parses the edited files; nothing compiled or run.

## Open
- No pool or curated row issue marks exist in the app source.
- Definition-load diagnostics (`📚️catalog`, `defect.subject`) still show defect paths; they address extension authors.

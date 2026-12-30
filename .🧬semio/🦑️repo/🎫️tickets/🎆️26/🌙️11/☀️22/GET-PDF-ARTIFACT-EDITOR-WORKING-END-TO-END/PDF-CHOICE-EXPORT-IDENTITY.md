# PDF form choice export identity

A normal Object-pane choice row cannot select a valid non-multiselect export containing a comma, and it alters leading/trailing whitespace of an export. The source path is deterministic, but the normal entry point has not been executed in a native or browser run; no product patch is mounted.

## Exact route

Paths are relative to `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/`.

* `🔎️inspector/🦀️.rs` choice rows use the exact export string as value, then `choice_row` supplies it as the action's `text` argument.
* `🎬️actions/🦀️.rs` decodes `fill-form-field` with `text_arg(args, "text")`, and dispatches to `fill_field` in `📄️document-edits/🦀️.rs`. The nonempty-string fallback in `✏️s/🔌️plugins/🗄️stdio/📇️registry/🧬️contract/🪟️window-kit/🦀️.rs` copies nonempty string contents without trimming.
* `✍️authoring/🦀️.rs::fill_form_field` clones the form first. For every choice field it splits the passed string on commas, trims each part, drops empty parts, and rejects multiple parts when multi-select is off. Thus selecting `New York, NY` creates two items and returns an error before `SetAcroForm`, form appearance or annotation mutations are returned. The original snapshot is immutable and the caller propagates the error before adding font mutations. A whitespace-bearing single option is converted to another string before validation, and may be rejected or select a different export if one exists.

## Independent fixture and source witness

`choice-comma-fixture.py` generates an unprotected combo with exports `CH`, `New York, NY`, and ` zone `. PyMuPDF and pypdf independently agree on the exact options, and both reopen a PyMuPDF-saved selection with exact `/V = New York, NY`. This proves that the fixture and expected choice identity are meaningful to two readers; it does not execute this product. Run the fixture with the ticket's isolated oracle Python through `repo tools exec --light node`, passing an output directory under the ticket generated folder. `choice-comma-source.test.mjs` checks the current production route predicates and the resulting split/trim against those values. Both passed.

## Safe seam and remaining proof

An inspector row represents one exact export token; its action contract should carry one string as one value, preserving all characters. Multiple selections need an explicitly typed list and independent item validation rather than an ambiguous comma-delimited string. In particular, do not add a fallback that guesses between an option named `a,b` and the distinct list `a`, `b`; do not silently reinterpret invalid input; preserve read-only and missing-widget refusal without mutation, and separately define empty export versus clearing. The form's existing option validation and appearance regeneration should operate on the resolved exact values. A narrow single-choice action may be possible, but the current shared handler also accepts multi-select strings and is invoked by more than the inspector, so replacing its parser without tracing every caller and schema is not yet a safe complete fix.

Before mounting, add a native entry-point regression that imports the generated fixture, invokes the actual row/action with the exact export, validates success and unchanged state on rejected input, persists, and checks both readers and appearance after reopen. Also cover comma, surrounding whitespace, empty export, list-vs-single ambiguity, read-only and multiple widgets. The independent fixture demonstrates reader expectations, not product Save/reopen behavior.

## Mounted narrow change

The editor now treats every nonempty value of a non-multiselect choice as one exact export, including comma, surrounding spaces, whitespace-only options and arbitrary editable combo text. Empty input still clears as before, and the multi-select CSV path is unchanged. Read-only and unknown noneditable values still refuse before mutation. The normal-action native regression and shared neutral vectors cover exact values, editable text, empty clear, multi-select and invalid values with snapshot equality on refusal. The old parser is red for four vectors. The independent Python/SQLite oracle passes seven vectors; the PyMuPDF-created and pypdf/PyMuPDF-reopened fixture confirms comma-bearing option and /V. The extracted actual Rust parser and vector assertions typecheck with pinned `--test -Zno-codegen`; both product Rust files parse with the pinned compiler. These checks do not run the native regression, product Save/reopen, Undo or browser. The mutation path remains the existing SetForm/SetAnnotation/SetAcroForm path, but undo is not independently exercised.

Empty exported options still collide with the clear command because both send empty text. Clearing also retains the pre-existing appearance behavior, which is not resolved in this slice. A typed separate clear/select intent and appearance verification remain follow-up work.

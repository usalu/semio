# Release-line Architect editor: Register list editing

Source `C` = `/Users/ueli/.l/3f08/c/e054220a673b` (untouched). Changed files: `/private/tmp/claude-501/s/302096737851/scratchpad/stage-release` (`FILES.txt`). **Nothing was compiled, linted, formatted or run.** Signatures were checked by reading only.

## Changed files (below `✏️s/🔌️plugins/🏛️architect/…/✳️any/✏️editor/`)

| File | Change |
|---|---|
| `🦀️.rs` | Three commands appended (`removeStep`, `renameStep`, `addStep`) with tool ids, extents, Artifact publication contracts, proofs, parser, classification, description, destructive flag, Input audience. Document reducer now passes the calling window's config. New `retained_typed_window_config_target` for `selectRegister` and `runReport`. Catalogue render gets the locale. |
| `🎮️commands/📋️register` | `remove_step` (reuses `remove_register_item`, so elements lose their adjacencies as with `removeElement`), `rename_step` (`rename-register-row`), `add_step` (reuses `add_register_item`, name `New entry` / `Neuer Eintrag`). |
| `🎭️modes/✏️edit/🪟️windows/📋️register` | Rows are steps without blocks, empty palette, `commands` offers only `renameStep` and only for catalog registers, three window-kind actions, localized empty text. An empty register that accepts new rows shows the host list with its Add button. |
| `🗂️catalog` | `register_name(register, locale)` from `RegisterKey::label()` (the 64 names the live repo uses), plus adjacencies and traces. |
| `📌️panels/📚️catalogue`, `📌️panels/🗿️artifact` | English and German headings, shortcut labels, register names, element kinds. |
| tests (windows, panels, catalogue, editor unit, declared-verbs) | Updated and extended; declared verbs 20 to 23, command roster 23. |

## Panel actions while another window is active

No follow-up action was needed. `ArtifactEditor::retained_typed_window_config_target` is the framework's way to address another window's config (FEM 2D uses it). `selectRegister` and `runReport` now address the focused window of the right kind, else the first attached one. Both already declare the WindowConfig lane.

## Known limits of this change

- `removeBlock` / `renameBlock` were not added: without blocks the host never sends them.
- The React host always shows Move up, Move down and a drag handle on a row (`moveStep`). These are not gated by `commands` and remain without effect. Hiding them needs a framework change.
- The host shows "Add a block from the palette." under every step without blocks, and labels the button "Add Step". Both are framework strings.
- The Add button cannot be hidden. Only 17 of 66 registers accept new rows (`add_register_item_operation`): stakeholders, users, activities, functions, elements, risks, requirements, assumptions, constraints, compliance_records, approvals, meetings, analyses, reports, issues, templates, traces. On another register with rows, Add is refused with `architect.register-not-addable`.
- Trace rows show "Untitled" and cannot be renamed; adjacency rows cannot be renamed. Delete works for both.
- With no Register or Report window attached, selecting from a panel is still refused and a report stays invisible. An attached but hidden report window receives the selection without coming forward.
- Catalogue shortcuts "Apply template" (empty template id) and "Search program" (empty query) are only translated, not fixed. The Inspection panel was not translated.

## Unproven

- Compilation of every crate, and all tests.
- That each of the 17 addable registers really builds a valid row (only elements is covered by the new test).
- Runtime: the window retargeting end to end, including that the other window redraws. On the agent preview lane there is no `ensure_for_target` step, so a never-configured target window could refuse with "declared window config target has no registered owner".
- The declared-verb law outcome for the new verbs and for `selectRegister` / `runReport`, which now act from any window.
- In `C`, the editor unit test expected 18 commands for 19 listed, and one register window test called `render` without its locale; both are corrected, other pre-existing test failures may remain.

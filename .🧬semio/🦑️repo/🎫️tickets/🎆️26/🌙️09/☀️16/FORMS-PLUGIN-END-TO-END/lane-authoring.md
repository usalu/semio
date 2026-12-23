# Lane authoring

## Done (finish order 1-7; `E` = editor of the Forms artifact)
- 1 Inspector: form description, welcome, thank-you, settings (new command `patchForm`); per kind rules, appearance, allow other, matrix rows and choices as lines, image alt, option image, option up/down (`patchQuestions`, `patchQuestionOptions`); English and German.
- 2 No new question arrives answered; seeds for every new kind (Rust and TS); catalogue and palette grouped; localized kind names in the `addBlock` argument.
- 3 Builder delivers only the asked rows (new window transient `builder/🫧️transient`), badges, previews, required, selection; commands declared: renameBlock renameStep removeBlocks moveBlocks duplicateBlocks duplicateStep addBlockAt.
- 4 Commands removeBlocks moveBlocks duplicateBlocks duplicateStep renameBlock renameStep showRows selectRange selectAllBlocks, on named ids or the framework selection; delete/backspace, mod+d, alt+up/down.
- Copy, cut and paste are the framework clipboard hooks (mod+c/x/v), not `copyBlocks`/`cutBlocks`/`pasteBlocks`: `Effect::ClipboardWrite` must not be built by an app.
- 5 New questions and pages land behind the selection; option reorder; bulk lines.
- 6 `forms_fault` + `support::fault_notices` (en/de); former silent no-ops now refuse.
- 7 Document tree search (`searchOutline`, config `outlineSearch`, mutation `set-outline-search` with vector and oracle entry); empty-state texts.

## Ran (`ts-tests.sh`)
- questions/authoring 4/4, edits planner 19/19, then the default list: schemas 23, binary 4, sqlite 18, transport 1, change-block-field 4, demo 1, templates 6 pass.
- consumers: 1 pass 1 fail, `@semio-tech/forms-js` not found (was so before). Window config and visibility editing files register no tests.

## Not run
All Rust is written, not compiled. New Rust tests: `commands/🧹️remove-blocks/🧪️tests` (one undo step for multi-remove, page removal, duplicate; paste; notices), builder windowing. No browser.

## Open
- Block-list host menu shows no copy/cut/paste entries (needs a framework way for an app to write the clipboard).
- Seeded labels and new page titles are English for every locale.
- Choice lines and any text over 512 bytes (one UI string) are shown clipped-marked and not editable in the inspector.
- Rust twin of the planner fixture; language-neutral vectors and third-party check for the new commands (`patchForm`, `moveBlocks` targets); tree search and catalogue grouping tests.
- Presence marks of other users (multi-user 9); template replace and import undo-step laws.

# Formula completion integration

The XLSX grid builds `WindowedEditableTableCell` records in `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🎭️modes/✏️edit/🪟️windows/🪟️main/🦀️.rs`. The framework table kit converts each into a retained input. Its cell contract currently carries only value, label, action, publication revision, and presentation.

The actual draft and keyboard event handling lives in `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/✍️input-views/🟦️.tsx`. `useCommitDraft` retains local edits and invokes the commit trigger only on commit; there is no draft callback or completion data in the input contract. A domain-neutral completion contract must carry the evaluator-owned candidate list through the Rust input props, builder, value wire, generated TypeScript and table kit before this renderer can implement a listbox without coupling the framework to XLSX. Keyboard handling must intercept listbox keys before `draftKey`, preserve IME composition, and replace the token at the caret rather than submit the draft.

A standalone matcher and three tests were added in the renderer input-views folder. It identifies the token surrounding the caret, excludes quoted strings and cell references, and filters a caller-supplied catalog. The light Bun run 20261221T025845550Z-17730-oeqfvq passed all three tests. It is not connected to the spreadsheet. Distributing a full registry in each visible cell input would duplicate catalog data inside the bounded UI arena; a shared catalog reference is needed. Accessible listbox, localized labels, keyboard interaction, wire transport and external-oracle coverage are still outstanding.

## Integration update

XLSX cells now carry a short locale-specific provider key through the generic input contract; the renderer imports the evaluator registry once and exposes an accessible listbox. Arrow keys move the active suggestion; Enter, Tab, and pointer selection insert the name at the caret; Escape dismisses the list. Existing opening parentheses are reused. English and German listbox labels are supplied. Mounted tests were added to the renderer editable-controls suite. The targeted repo test and typecheck have remained queued for capacity; the mounted suite has not yet been verified. A direct Vitest attempt was refused because the owner policy was not set.

## Argument hints and browser journey

The neutral signatures catalog and JSON schema cover common evaluator functions; a Bun test uses Ajv to validate the catalog and checks each name against the evaluator registry. Nested calls, quoted delimiters and comma/semicolon argument separators are covered by a neutral fixture. Run 20261221T031158544Z-45336-6r9vx5 passed seven tests. The mounted input displays the active argument with an accessible English or German status label.

The ticket contains formula-browser.ts and formula-browser-oracle.py to exercise keyboard and pointer completion, hints, both locales, and exported workbook formulas and cached values through openpyxl. Run 20261221T031124389Z-44008-e9efkj reached Playwright but failed at boot because localhost:6272 refused the connection. A fresh source-cut dev pane was requested through repo dev and is waiting for host capacity.

Additional escaped-quote and grouping cases pass in run 20261221T031244553Z-46866-rlx58n (nine tests, 24 assertions).

German signature names are now covered exhaustively and the schema/catalog/fixture tests pass in run 20261221T031418261Z-50360-f78o2p (ten tests). The fresh pane reached catalog staging; its inner capacity admission is queued behind the native cargo task. The mounted test also covers pointer selection and Escape but remains unrun.

Mounted renderer suite passed 138 tests, including both locale completion, pointer, dismissal and localized argument hints, in run 20261221T031824876Z-58109-i2aeu1 through the renderer Vitest configuration with explicit owner policy. Concurrent input edits temporarily removed the argument hint panel; it was restored before this passing run.

Retained wire conformance passed 7 tests in run 20261221T032004438Z-61521-habix5, including an explicit completion-provider field fixture and unchanged absent-field shape.

The table grid previously clipped positioned lists through the cell’s truncate class. Editable cells now allow overflow and the completion panel is anchored under its input; pointer selection stops propagation to grid picking. The mounted editable-controls suite passed 138 tests again in run 20261221T032151637Z-65032-0wut9a. The table-picks file is not registered in the current renderer Vitest configuration, so a direct attempt selected no tests (run 20261221T032235699Z-66451-gkxxde). Real grid clipping remains subject to browser verification.

The dev pane catalog admission remained queued behind cargo for over nine minutes; session 25225 remained alive. Its source cut predates the restored hint panel and overflow fix, so any eventual run needs a fresh source cut to prove the final work.

Argument tracking now isolates separators inside array literals; run 20261221T032400518Z-69051-359st1 passed eleven focused tests and 52 assertions.

Completion matching now shares completion-cases.json between the TypeScript implementation and independent openpyxl tokenizer oracle. The implementation passed four cases in run 20261221T032510767Z-71478-a10882; the oracle agreed in run 20261221T032616784Z-73476-cnlos5, synthetically closing the incomplete expression to tokenize it.

Quoted worksheet names are excluded from completion; five shared fixture cases pass both the TypeScript matcher (20261221T032700266Z-75476-3o0ryt) and openpyxl tokenizer oracle (20261221T032700244Z-75477-qa9azy).

The stale pane was cancelled after the build-script naming fix. A new source-cut launch initially exposed a concurrent duplicate declaration in the dev launcher; the duplicate hardcoded predicate was removed in favor of its existing schema-based definition. Both launcher regression tests passed (20261221T032853679Z-79612-nevgab). Fresh pane session 25791 is awaiting capacity.

Formula preview is skipped when the draft equals the published value. The mounted regression suite passed 139 tests in run 20261221T033306187Z-88234-53mvaf. The browser journey now checks localized 3→4→3 draft previews and immediate stale-result removal before Enter, followed by its unchanged openpyxl save oracle. This journey remains unrun against the fresh pane; session 25791 is still waiting at generated staging.

The browser journey creates a local blank workbook with openpyxl, opens it through the picker, and tests both locale previews before the existing save oracle. Its fixture generator passed in run 20261221T033517277Z-94949-owynmr. The actual journey still awaits pane startup.

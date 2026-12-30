# Graph note editor Escape and blur ordering

Read-only live-source review 2026-12-28. NodeGraph/🖼️dag-overlays/🟦️.tsx:656–683 documents Escape as leaving a note unchanged. Its key handler first focuses the nearest role=application element and then calls close(null). Moving focus synchronously blurs the textarea; its onBlur calls close(value), which sets the closed ref and invokes onClose with the edited text before the Escape handler reaches close(null). The later close is ignored. Thus Escape can save the edit when the parent application is focusable. The same premature-blur pattern applies to the exact slider editor directly above. NodeGraph/🟦️.tsx:70,727 imports and mounts GraphNoteEditor for noteEntry, so this is not an unused export. No compiler or browser was run; this is a source-level event-order finding.

Smallest test: render the real editor inside a focusable role=application parent, change the text, press Escape, and assert onClose was called once with null and focus returned to the parent. Also assert Enter commits once and a normal blur commits, and add an IME-composition case. Close/mark the intended result before moving focus, while preserving those behaviors. Existing ticket evidence search did not find this case.


## Fix and verification

Both the note editor and exact slider input now capture their containing application element, close with the intended Escape or Enter result, and then return focus. Their existing one-shot close guard prevents the resulting synchronous blur from committing a second value. Ordinary blur still commits.

The language-neutral `graph-editor-escape-cases.json` is checked against `graph-editor-escape-schema.json` with AJV and its expected commit/focus results are independently checked in SQLite by `graph-editor-escape-oracle.ts`: run 20261228T054920170Z-18229-uifcli passed all three event cases. `graph-editor-escape.test.ts` exercises both actual React components in a focusable application using those cases. Before the fix, run 20261228T054930646Z-18908-dk5ek2 failed exactly the two Escape tests and passed the four Enter/blur tests. After the fix, run 20261228T054959614Z-20593-xzjoky passed all six. No native compiler, Vite build, or browser was started.


## IME composition

Both handlers now stop propagation to the graph and return when the native keyboard event reports active composition, before preventing its default action or closing the editor. The shared neutral fixture includes composing Enter and Escape; AJV and SQLite validated all five events in run 20261228T055147721Z-27555-o3w6kb. Before the guard, actual React DOM keyboard events with native isComposing reproduced four composition failures while the previous six controls passed (20261228T055147537Z-27556-65h0p9). After the guard all ten cases passed, including focus, default-action and graph-propagation checks (20261228T055229305Z-30026-gzbgyn). No native compiler or browser was started.

# Numeric inspector keys during composition

The glTF inspector publishes numeric properties as blur-committed inputs. Their renderer handled Arrow, Page, Home and End as number controls before checking whether an input method was composing. A mounted actual UiNodeView reproduced composing ArrowUp being prevented and changing the draft instead of leaving the key to the input method.

The number-key handler now stands down while the browser marks the key event as composing. Existing composition-aware draft and continuous-press handlers then also stand down. This is limited to keyboard events; it does not claim complete IME coverage of every continuous input event.

The neutral fixture covers six composing navigation keys, a continuous number field, and a normal ArrowUp. The mounted test checks browser event cancellation, displayed draft, no emitted intent and focus. The existing independent number-control corpus exercises ordinary field and stepper keys, typed values and limits. Ticket inspector-composition.vitest.ts via repo tools exec --light vitest: 15 passed across both files. Before the fix the composing ArrowUp test failed while the normal ArrowUp passed. No native build or real IME/browser run was performed.

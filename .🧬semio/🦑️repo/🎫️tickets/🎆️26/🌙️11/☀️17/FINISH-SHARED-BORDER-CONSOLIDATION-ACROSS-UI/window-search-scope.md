# Search and panel ownership in simultaneous editors

## Behavior and decisions

Window search resolves the target's active window before looking up an input. An inactive or detached owner cannot redirect deferred focus to another editor. A folded line sends the draft to its own model. A lookup without an explicit window uses the shell and declines ambiguous matches. Nested window inputs are excluded from the parent search.

The Window component cancels a pending search opening on deactivation, unmount or a change to the window, input or session identity. Canvas retains the event target through its focus microtask.

I treated transient panels in separate shells as independent. Each shell checks ownership before handling Escape and outside pointer presses. A menu in another shell no longer blocks Escape. Within a shell, a menu retains priority. A panel mounted without a shell keeps document-level dismissal.

## Reproduction and verification

- The two-window JSON cases reproduced six failures including Space submitting 19 instead of 42, typing 7 publishing 197 to the peer instead of 427 to the owner, and Escape clearing the peer. Two further checks reproduced inactive window fallback and a delayed unfold taking focus after switching editors.
- The panel JSON cases reproduced three failures. Escape and pointer presses folded both shells, and a peer menu blocked local dismissal. The fourth case verifies that a local menu still owns Escape.
- React Testing Library and Vitest passed 94 tests in six suites. The Panel fixtures use real icon components and typed tab definitions.
- The Chromium case mounted two active Window components with distinct English and German shell scopes. It typed through each viewport, waited for the matching field to take focus, checked the model drafts and rechecked the first editor's field after typing in the second. All 45 tests in the four panel and feedback suites passed.
- The renderer run passed 961 tests in 48 files. The runs overlap. Three.js warned about multiple instances during the earlier renderer run.

- TypeScript reported zero errors for 1,255 selected sources from an 8,270-file program.

## Limits

These checks cover the shared browser components and selected renderer paths. They do not prove all editor workflows, native shell linking, the full device and operating system matrix or complete visual consistency. See [native search](native-search.md) for native validation.

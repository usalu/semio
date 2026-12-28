# Shell input owner

The missing shell-input module is imported by ShellScope, PanelGhost, Select, Popover, keyboard areas and window exclusivity. No copy was found in the retained cuts or git history at that extracted path. The earlier HEAD version of ShellScope contains the authentic activity implementation: reference-counted roots, shared transient state, pointer/focus activation, direct innermost-root ownership and active-shell ownership for page-level events. Those behaviors were restored at the shared owner, retaining the original state keys.

The new layer query resolves the event owner and filters matching DOM layers to that same owner, including separation of nested, sibling and unowned layers. A neutral JSON case matrix and jsdom/Vitest checks pass: 2 tests. A direct generic Vitest call cannot discover the existing ShellScope component suite because its filename is nonstandard; its registered `repo test-file` route was started.

The registered `repo test-file` invocation for the existing ShellScope component suite timed out after 300 seconds without returning a test result. The focused two-case jsdom suite remains green; the broader component suite is unverified.

The same existing ShellScope component suite subsequently passed all 12 tests through a ticket-local Vitest config selecting its exact nonstandard filename and jsdom.

# Scoped window focus

The React focus-window action and agent port previously searched document-wide for a window tab and tab-panel id. Two mounted shells can reuse those ids, so a request in the second shell focused the first shell. Both paths now pass their own shell root, and window and row focus share the dock-body lookup under that root. Detached roots refuse focus, including while waiting for a newly opened window to mount.

The new neutral scope fixture drives a mounted React Mode test with two sibling shells and the same window and panel ids; jsdom independently observes document.activeElement. The focused window suite passed 26 tests and 54 assertions. The combined window/row suite passed 53 tests and 108 assertions before the final mounted case was added; focused TypeScript checks of the five production/test sources and the final test report zero diagnostics. The complete OS shell was not booted.

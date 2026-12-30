# Background thumbnail scheduling

The shared DocumentLibrary thumbnail keeper could start a settled picture export even when the browser tab was hidden. The browser tracker now waits for visibility before requesting idle time and rechecks visibility when the idle callback runs. Cancellation removes the visibility listener and any pending callback. A hidden-then-visible capture runs once; cancelling it avoids that export. This reduces the observed scheduled export count from one to zero while hidden in the controlled test; it is not a measured wall-clock startup improvement.

The focused Vitest thumbnail suite passed 33 tests using `thumbnail-visibility-vitest.config.mjs`, including the shared JSON cases and a hide-after-idle-scheduling test. `thumbnail-visibility-oracle.mjs` independently exercised the actual scheduler source with four mocked-event scenarios and passed. The managed `repo test-file` request was cancelled while waiting for host capacity after the focused test passed.

This is a shared DocumentLibrary improvement; Sourcing's compatible picture output and a release-browser performance effect have not been established.

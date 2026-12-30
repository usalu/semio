# Document import regression

The active window-scoped preview was created after file reading, preventing cancellation during a slow read. It now starts from the selected file and sends cancellation through the read and import signal. A localized progress notice offers cancellation if the preview is not ready by the reveal delay. Preview ownership remains scoped to the shell and source window.

The tests mock the active `.tsx` preview port, provide the owner and window, and explicitly select English before each test. The archive fixture has the wire contract’s `parent_pack`, `parent_spr`, and `members` fields. The caller passed encoded bytes to an outcome helper requiring archive objects; it now passes the archive objects directly.

Focused jsdom Vitest: 22 tests passed after correcting the archive contract. The first run passed 21 of 22 tests, including both cancellation scenarios, and exposed that mismatch. Blocker g1-m02-494 records the queue.

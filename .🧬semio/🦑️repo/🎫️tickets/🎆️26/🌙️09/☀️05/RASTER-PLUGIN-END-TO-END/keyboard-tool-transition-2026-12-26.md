# Keyboard activation during tool changes

The Composite already captures pointer-down when the active tool input is pending or the scene still names the previous tool. The pixel editor's Enter and Space activation did not pass through that guard: a keyboard stamp, fill, selection, or gradient commit could use the previous scene tool while a shortcut was in flight.

The host now applies the same live transition check to unmodified Enter and Space targeted at the pixel editor. Other shortcuts, modified keys, cancellation, and other editor surfaces remain available. The language-neutral transition fixture covers pending input, a settled register ahead of the scene, an aligned scene, and unaffected shortcut keys. The mounted React/jsdom test exercises event cancellation at the actual editor boundary.

Verification: the focused repository test-file passed all 12 tests on snapshot 11f0ce808ebf. The runner reported one changed fixture; the subsequent change only reformatted the same JSON values. A focused type check was submitted but cancelled while awaiting capacity so release and native jobs could proceed. The earlier acceptance report records the pointer problem on a previous build; this change addresses the separate keyboard path and does not establish a fresh end-to-end browser acceptance.

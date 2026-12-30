# Draw online opening during first worker setup

After the startup download succeeded, the first visit could still wait for service worker registration or a stalled activation without an online option. The launcher now keeps Open online available during that wait. Choosing it starts the editor immediately and clears the startup timeout and listeners. Registration already submitted to the browser can still finish, but a late result does not trigger a second startup or attach update handlers for this startup attempt.

The neutral regression exercises pending registration and pending activation. Both failed before the option was added. The full launcher and offline suites passed 69 tests, and a controlled release passed inventory, temporary promotion, and installed-byte verification.

The [preview tracker fixes](library-preview-head-dec30.md) avoid exporting an already pictured head again and observe saves from the same store. The tracker suite passed eight tests, the thumbnail components passed 29, and the mounted preview checks passed three. An isolated Vite witness verified eleven authored module inputs and eleven output chunks, including the updated tracker, with other imports external. The full mounted library check still relies on the [shared custody integration](browser-custody-integration-audit-dec30.md).

Both canonical producers remain live in host memory admission. The unchanged Pages preview is `7ab3157cb4d5c4a35cec3f868c097baeac0799fe54b4ff452a0ce70caad09c20`. Live browser verification and a production installation are pending.

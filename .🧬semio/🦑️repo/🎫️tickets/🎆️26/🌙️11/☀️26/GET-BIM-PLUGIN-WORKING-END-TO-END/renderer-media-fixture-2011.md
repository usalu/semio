# Renderer media fixture

The managed DOM failure 20261220T200545082Z-68316-zbj37c was a test fixture omission. createPluginHandleScope always creates an unsolicited host-effect owner, while the cancellation test constructed a partial scope without it; the succeeding queued command called the normal owner even with no effects. The test now constructs that real owner and verifies that no unsolicited effect is delivered. Production routing and nested acknowledgement behavior were not changed.

The exact managed DOM suite passed all 20 tests in 20261220T200919879Z-74406-n8nq1n, source snapshot 11c31e025d23; the runner reported all 4002 inputs unchanged on the live tree.

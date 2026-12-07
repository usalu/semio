# Retained Recipe Row Lifetime

The authenticated snapshot row map was stored in a WeakMap keyed by the issued overlay. The retained playground callback keeps that overlay alive after Cargo preparation for sealing, renderer and component compilation, and the served child. Thus the map could remain reachable for the full overlay lifetime; this is a source-lifetime finding, not a measured heap reduction.

The post-batch component seal checks the held lock, inputs and physical observations and does not consult the replay index. The Cargo batch now invokes its issued bridge's row release in its finally path before retiring the exclusive lease, including failure or cancellation. The release drops only the optional map entry. Any later replay reacquires and authenticates snapshot rows and rechecks the original roots and selected bytes.

The focused replay suite passed 12 tests and 70 assertions after the change; the additional batch-retirement test passed separately on success and callback failure. The row test uses SQLite independently to confirm one initial read and a second authenticated read following retirement. No running owner was changed and no heavy build was started.

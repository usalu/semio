# MCP Receipt Observed Roster

Missing-component admission now enumerates the complete catalog output tree in the receipt writer's order with bounded entries, per-file bytes and aggregate bytes, reads each file through the physical observer, and checks the selected receipt against those observed bytes. It checks the selected four files and roster again after replaying receipt input observations. The receipt helper uses the existing generator and input checks and hashes the observed bytes using the existing output receipt framing.

This detects a receipt that matches a different reread of the directory instead of the selected bytes. It does not establish that the mutable tree was a single retained generation or prevent a later writer from replacing it. The publisher and composition still need the retained publication and selection authority described in `mcp-catalog-retained-reader-boundary.md`.

The focused fixture compares the new validation against a receipt written by the actual writer, including a nested directory ordered before a similarly prefixed sibling; it tests changed and omitted observed bytes and uses SQLite as an independent outcome oracle. It passed together with the publisher and physical read tests through `repo capacity run`: four tests and 28 assertions.

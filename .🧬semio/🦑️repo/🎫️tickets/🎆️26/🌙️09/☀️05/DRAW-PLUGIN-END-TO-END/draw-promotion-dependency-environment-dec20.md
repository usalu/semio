# Promotion Dependency Environment

Live promotion imported a missing dependency-heal child environment export. The repair owner now projects an already verified exact-version private bootstrap into the child `NODE_PATH`, preserving existing entries and respecting the heal bypass. An unavailable, incomplete, or locked bootstrap leaves the environment unchanged. This follows the existing sealed fallback's child module-path convention and does not install or retarget dependencies.

The dependency-heal suite passed all 15 tests, including the neutral SQLite bootstrap readiness cases extended to verify child environments and bypass. A direct registered Bun import of the live promotion module passed. The isolated playground launch is verified separately by its owner.

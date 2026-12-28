# Handle owner selection probe

The standalone probe extracts the current Rust selection expression from the Puzzle2D Block hub and compiles it with typed stand-ins for paged text, catalog rows, and handle templates. The stand-ins implement only the methods and fields used by that expression; it does not exercise snapshot serialization, actual paged collections, DSL validation, or the full route.

On 2026-12-28 the probe passed for two owners with a colliding ID, preservation and ordering of an unused owned kind, an ambient duplicate suppressed by its owner, ambient fallback for a referenced missing ID, exclusion of a foreign-only ID, and exclusion of unused ambient rows.

Input: `handle-owner-probe.py`. Generated Rust source and executable are placed under `🗑️generated`; they are disposable.

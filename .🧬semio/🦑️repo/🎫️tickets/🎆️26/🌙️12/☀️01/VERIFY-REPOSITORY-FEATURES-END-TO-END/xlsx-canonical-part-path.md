# Bounded canonical worksheet part paths

The Store-bound worksheet lookup now validates the exact normalized worksheet part path incrementally before transferring its address. Each cursor turn reads at most its granted bytes. The final authority handoff no longer scans or decodes the path. The earlier XML part lookup already compares the normalized bytes to the selected XML part's UTF-8 path, allowing only leading ASCII slashes before that match. The canonical path cursor rejects those leading slashes and reuses the same validation for cold address callers.

The focused test failed before the cursor was installed, then passed all 15 neutral cases at grants of 1, 2, 7 and 64, including Unicode names, dot and dot-dot segments, alternate separators and stable terminal states. An independent POSIX path reader matched the fixture. The Rust test also checked byte-for-byte progress on a part path with an 8 KiB segment at one-unit grants. Both changed Rust files passed syntax parsing and repository limits found zero overages. The inferences test closure is at 3,961 of 4,000 active lines.

A full managed build of these sources and a mounted cancellation run are still pending. Worksheet output still needs to separate the allowed semantic step count from the physical bytes needed to write a UTF-8 scalar or a node index. The revision traversal and later Store phases also remain open.

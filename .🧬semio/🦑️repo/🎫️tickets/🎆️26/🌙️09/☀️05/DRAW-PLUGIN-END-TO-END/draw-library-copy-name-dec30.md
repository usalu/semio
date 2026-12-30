# Distinguishable duplicate names

For a long document name, the library previously appended the localized copy marker and then cut the whole result to 256 UTF-16 units. This removed the marker, making the copy indistinguishable by name, and could split a surrogate pair. Mounted English, German and fallback-language cases reproduced the missing marker.

The library now chooses the longest Unicode-code-point prefix that leaves the full localized copy label within 256 UTF-16 units. This also accounts for fallback labels containing the name more than once. A short name remains unchanged. The language-neutral fixture covers long ASCII, supplementary characters, fallback localization and a short name; SQLite independently checks the markers.

Validation: the naming test and six existing mounted integration suites passed 84/84 across seven files, including actual memory-store document operations. The long-name cases use an explicit library double; no physical device or live browser persistence is claimed. Run: repo tools exec --light vitest -- run --maxWorkers 1 --config '<ticket>/draw-copy-name-vitest-dec30.mjs' --configLoader native, with SEMIO_TICKET_DIR set to this ticket.

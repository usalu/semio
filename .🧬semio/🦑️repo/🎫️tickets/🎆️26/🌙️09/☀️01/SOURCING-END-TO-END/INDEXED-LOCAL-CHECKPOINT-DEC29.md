# Indexed local checkpoint reads

The mounted Document Library owns one keyed catalogue read through the established Browser Store `entry` contract. An eligible remembered document opens without enumerating the catalogue. Unknown, deleted or wrong-schema entries use the eligible newest selection.

Healthy checkpoint reads require the current head link and recomputed digest to agree. A proof matching the head uses that checkpoint's exact key. Older proof and repair cases retain the verified history scan. The independent SQLite-backed catalogue and checkpoint suite passed both tests with 26 assertions, including a corrupted checkpoint, mismatched head, and concurrent replacement during recovery. Document startup passed 23 tests and 66 assertions. Portable archive and initial checkpoint publication tests in the broader Store suite exposed separate failures that are being repaired now.

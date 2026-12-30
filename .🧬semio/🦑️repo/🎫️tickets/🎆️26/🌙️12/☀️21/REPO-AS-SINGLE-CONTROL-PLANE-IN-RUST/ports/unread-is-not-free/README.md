Unread is not free: the deleting places. TypeScript part (25 files); Rust is `../unread-is-not-free-rust`.

A mount table or image listing that was not read no longer counts as "nothing mounted" / "nothing attached".

- `hdiutil info -plist` without an `images` array is unknown, never "no images" (`diskImageRowsOfInfoV1`, the three detach bundles).
- `mountedImageGeometryV1`: an unread listing throws. Stale storage retirement reads the mount table (`🗻️mount-table`) before it removes a namespace.
- Fleet collect and orphan images read the listing through the shared reader; a torn or oversized one is unknown.
- cache-gc runner and both snapshot lane stores list mount points through `🗻️mount-table`. The runner is cut on the live file with empty-strays in it.
- Sandbox image list throws while unlisted, so no tree is removed.
- Holder census: an empty listing of the whole machine (`open`, `descriptors`, `working-directories`) is unknown (schema `wholeListings`, TS, Python oracle).

Windows: `cacheMountPointsV1` and `snapshotMountsV1` answered `[]` before. Now they answer `read` with one row per drive path of `mountvol` (not "no rows"), or unknown, and then nothing is collected. The parser is tested against a documented listing only, never against one recorded on Windows; if the real output differs, Windows collects nothing until that is fixed.

The schema may go before the Rust: the Rust census reads the schema by key and ignores `wholeListings`.

`reverts-live.py`: every remaining hit is a rewrite of holder-listing / mesh-2 lines made by aadd8 (the `name` argument of `judgeHolderListingV1`, its test calls, the census bundle).

The 7 mesh reds before `mesh-without-host`: sshd end to end (ssh exits 255 in the sandboxed run), restart-replica (asks the real `launchctl`), five emergency tests whose mounted-volume stand-ins are not what the module reads.

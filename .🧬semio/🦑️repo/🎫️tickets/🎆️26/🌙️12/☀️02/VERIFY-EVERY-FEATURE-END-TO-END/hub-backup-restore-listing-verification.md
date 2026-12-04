# Hub Backup and Restore Listing Verification

The production snapshot check used a substring search over the serialized directory response. It accepted a different space whose name included the expected space ID. The regression reproduced this failure before the fix. The drill now requires HTTP 200, an array response, and a row whose authoritative `space.id` exactly equals the expected ID.

The language-neutral fixture covers an exact row, a similar ID and label, an ID in the wrong field, an error response, a non-array response and an empty collection. The test executes the production snapshot function against each response and checks the expected verdict with an independent SQLite JSON query. Both the backup-restore and Local Hub Host suites passed, totaling 32 tests and 256 assertions.

The ordinary backup/restore run is still in graph planning. Its implementation compares original and restored file hashes, reopens the restored Hub, and checks its recorded frontier, checkpoint pair, descriptor and next edit. The current candidate roots are ephemeral. The acceptance record refers to an optional roots field that is never populated, so the existing record cannot independently reopen a retained SQLite file. The focused run establishes the listing check and Host laws. The full managed drill and a retained or in-custody SQLite integrity check remain open.


## Physical archive relocation

The Windows run invoked registered platform tar twice through the exact production archive-argument helper. It ran from two distinct diagnostics roots, packed a closed WAL-mode SQLite fixture and a Unicode-named nested state file, and extracted into a different data root. The 17,920-byte archive reproduced both file hashes before the restored database was opened. The independent SQLite driver then returned `ok` from `PRAGMA integrity_check` and read all three exact authored BLOB payloads, including empty and invalid UTF-8 bytes. The local fixture is independent of the still-running managed Hub acceptance path. [Physical archive harness](verify-hub-archive-relocation.mjs)

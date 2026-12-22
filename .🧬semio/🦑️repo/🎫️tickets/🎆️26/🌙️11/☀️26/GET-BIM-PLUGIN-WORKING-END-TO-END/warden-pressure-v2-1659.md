# Warden Pressure Checkpoint V2 Migration

The live warden loop imports `createPressureCheckpointsV2`, while the checkpoint implementation only exports V1; the launch error is reproduced in run `20261220T165647799Z-20913-ct7qkn` and the memory test is red at import in `20261220T165817528Z-21622-5l32xj`. The V2 schema and tests require bounded memory totals, precise process birth evidence, grant ancestry and privacy-preserving ownership links. They are a substantive migration, not a renaming.

The authored ownership test imports two files that are absent: `ownership.json` and `windows-ownership.json`. The current `HostWardenRowV1` lacks `residentKilobytes` and `birthEpochMs`; the Windows `readHostProcessRowsV1` does not project either, and the native Windows process interface/schema do not acquire a process birth time. The existing independent SQLite memory oracle passes in run `20261220T165927613Z-22202-kfojz5`, but cannot validate the missing ownership vectors or Windows native handle behavior.

No source was changed: substituting V1 or fabricating birth identities would violate the authored V2 contract, and completing the missing Windows native interface and ownership corpus requires coordinated implementation and tests. The launch remains blocked pending coherent V2 completion.


## Windows process birth and grant identity (17:04 UTC)

The coordinator independently completed the V2 checkpoint module and missing ownership fixtures after the initial observation. In parallel, the native Windows census now reads `GetProcessTimes` on the same handle as process memory, converts FILETIME to bounded Unix epoch milliseconds, and returns null on access failure or invalid time. Its schema declares the creation field; the unmanaged projection carries distinct working-set KiB and birth time. The warden grant matcher requires exact birth when available and refuses an explicitly dated grant when a Windows census has no birth evidence; POSIX retains its existing elapsed-time tolerance.

Native fake-kernel, typed-schema, Python FILETIME oracle and SQLite grant identity tests passed in `20261220T170413280Z-25492-imf9ge` (10 tests); related Windows and footprint consumer suites passed in `20261220T170438587Z-28578-cu3n1r` (19 tests). The original grant identity regression was red in `20261220T170331026Z-24326-gdrbzb`; native process row birth was red in `20261220T170032701Z-22760-t0ui4j`. The native kernel interface has not been run on a Windows machine.

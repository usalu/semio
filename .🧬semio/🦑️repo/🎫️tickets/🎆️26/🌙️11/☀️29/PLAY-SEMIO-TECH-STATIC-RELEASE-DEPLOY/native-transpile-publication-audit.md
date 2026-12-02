# Native Transpile Publication

The frozen workspace published the executable under its lexical .cache path while the enforced Products store resolved through the machine state directory. The destination therefore escaped the storage boundary. The shared publication path now derives the Products root from repositoryCachePartitionRootDataV1, matching the store and existing browser consumers; producer and executable lookup use that same path. Mode, platform, artifact admission and destination custody remain intact.

A focused Bun test using language-neutral path cases and an independent SQLite concatenation oracle failed before the change and passed afterward for release/darwin and prototype/win32, including the build-needed lookup. The sibling browser product root consumers already use the same machine-aware resolver. The frozen lane was not modified.

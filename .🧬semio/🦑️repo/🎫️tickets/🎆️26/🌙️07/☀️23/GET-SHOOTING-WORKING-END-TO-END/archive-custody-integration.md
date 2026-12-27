# Archive attachment custody integration

The focused archive transfer test uses the real browser blob store with the repository's IndexedDB double. The shared 196,608-byte, three-chunk byte-tree fixture is independently addressed with `@noble/hashes`; archive staging pins its chunks and root, a second store instance reconstructs the exact bytes through the export collector, and acknowledgment releases the holder. A same-size altered attachment is refused after staging; rollback removes the archive holder while preserving an existing document holder of a shared chunk. Unpinned data may remain in the evictable cache, as the store contract permits.

Run `20261226T215255824Z-39427-v4880k` passed both tests with twelve assertions. This exercises the production store against the repository's IndexedDB double, not a native browser IndexedDB implementation. No browser, full build, or production source change was needed.

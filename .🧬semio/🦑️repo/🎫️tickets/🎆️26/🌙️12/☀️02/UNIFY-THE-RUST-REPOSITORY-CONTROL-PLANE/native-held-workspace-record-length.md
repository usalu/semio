# Opened workspace records retain their size across a read

The workspace reader opens physical records under a held directory. An empty file could grow after its initial size check and still return an empty record. At exact 16 KiB chunk boundaries the earlier reader could likewise return the initial prefix of a growing record. The red regression returned `Some([])` where the fixture required a conflict.

The reader now checks the final byte length on the same open file descriptor after the last cancellation checkpoint and accepts the buffer only if the initial length, final length and byte count agree. Opening another path at completion could wrongly reject an atomic replacement by a legitimate publisher. The implementation continues to read the opened predecessor and uses a buffer of exactly its measured length.

Six neutral cases cover empty, single-byte, 16 KiB and 32 KiB records with unchanged and growing lengths. The Rust workspace suite passed all 64 tests on macOS. An independent SQLite byte-length comparison passed all six cases in the repository’s Bun test runner. The same physical regression passed in a disconnected ARM64 Linux 6.18.60 guest. Its test executable SHA-256 was d03f76227bc8a34954726e8bde54ea4ddf12b66c5398847b04d2cda33e208d5a. The public fleet reported no ready Windows checkout candidate, so native Windows execution is still open.

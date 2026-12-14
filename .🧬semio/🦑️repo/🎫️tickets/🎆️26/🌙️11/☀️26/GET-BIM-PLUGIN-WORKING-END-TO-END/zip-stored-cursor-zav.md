# Borrowed Stored ZIP Cursor

The `🗑️generated/zav-zip-stored` two-file stage adds a bounded stored-entry cursor over the existing parsed ZIP archive. It scans CRC in caller-sized turns before lending any bytes, then lends borrowed payload slices without duplicating the archive. It refuses mismatched sizes, unsupported methods and truncated input. Existing neutral archive vectors drive a Rust test using the third-party zip crate; a corrupt payload case requires refusal before lending. No production source was changed.

Python stdlib zipfile and zlib independently wrote and read seven stored entries from the same existing neutral corpus, including the UTF-8 entry name and empty payload (run 20261212T082106605Z-47835-jkkdsy). This validates the independent vectors, not the uncompiled Rust implementation. Rust tests and cross-platform runs remain open. The normal ZIP parser still allocates its central-directory entries, and this read cursor is not a BCF writer or mounted publication.

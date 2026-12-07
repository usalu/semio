# Hub Bounded Blob Read

`HubBlobStore::open_bounded` now opens the requested `ContentHash` without cloning its bytes. The returned `HubBlobRead` retains the exact opened file or borrows the immutable in-memory entry. `verify_next` checks at most 8192 bytes per call against the Hub's BLAKE3 address; `read_range` accepts a caller buffer and copies at most 8192 bytes only after verification, and `close` releases the handle. A held file survives pathname replacement. Official durable CAS writes now stage and sync an exclusive same-directory temporary and publish by a create-if-absent hard link, so concurrent stores cannot truncate an already published file. Unsupported hard links return an error rather than falling back to an in-place write.

The file handle does not stop out-of-band in-place writes to the same inode. The source contract therefore requires the backing file to remain immutable; such mutation is outside the Hub store's authority. A cancellation during an in-flight temporary-file creation can leave an orphan staging file, but never exposes an incomplete canonical blob. The normal cleanup is asynchronous; the cancellation fallback removes its known temporary synchronously.

The neutral fixture covers empty, five-byte and multi-page blobs and ranges. An independent `@noble/hashes` BLAKE3 oracle passed all three addresses. Rust tests cover both backing owners, verification, range limits, hash mismatch, held-file replacement and concurrent CAS publication. `rustfmt --check` parsed the implementation and test file with formatting differences; the Rust tests have not been compiled or run. No system data was read.

The handle is an async Hub API, not a synchronous `ByteReadSource` or an original Work loan. A future host producer must page bytes into source-owned retained storage under the initiating operation, validate its lifetime and cancellation, and lend those pages to the Layout scanner. The existing app has not been mounted to this seam; Hub and the editor remain separate owners.

## Owned source acquisition

The Hub store can now prepare an owned address with a synchronous lookup, release its parent lock, and open and verify the source afterward. An ephemeral source holds the existing immutable allocation. A durable source takes ownership of its opened file. Neither verification nor a later range read requires the parent store to stay locked or alive.

Durable CAS duplicate writes now compare existing files a page at a time, including when another writer wins publication. A mismatch beyond the first page still fails the write. Verification rejects a zero-byte buffer for a nonempty unverified source so a caller cannot poll indefinitely without making progress.

The existing three neutral cases passed the independent noble BLAKE3 oracle. An independent comparison also found a final-byte mismatch in the multipage case. The new native witnesses use a real Hub Store mutex, check that the memory owner is the same allocation, and open the durable address after retiring its store. These tests and the pinned Rust syntax check are pending under managed compiler capacity. Production Package still needs the generic storage and browser host adapters plus the original-use authorization before it can consume this backing.

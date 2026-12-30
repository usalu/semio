# Merge and history export memory route

Read-only source review; no browser, build, allocation measurement or product change. The 3.6–3.9 GB limit is process-tree attribution and does not establish a culprit; guest linear memory was reported at 665 MB. A 4000×3000 RGBA input is 48,000,000 bytes.

## Snapshot read (not on the confirmed gate path)

`🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧷️actor-reservation/📖️snapshot-read/🟦️.ts` retains every native export chunk in `chunks`, then allocates a complete output buffer, then copies and zeros chunks. At assembly there are at least two archive-sized byte sets, alongside guest memory and any transport data. `🎭️actor/🟦️.ts` also converts each reply through `Uint8Array.from`; its contribution is chunk bounded, not archive sized.

A bounded remedy is to allocate one buffer after status declares a nonzero, policy-bounded total, then validate each handle, chunk bound and aggregate before copying it into the output and releasing its source. Preserve EOF exact-length checking, original handle ownership and cancellation on all failure paths; zero the destination on failure, and never publish partial data. This saves one archive-sized collection, but cannot yet be claimed to fix the measured peak. Fixtures: multiple chunk sizes including zero, oversize, wrong handle, early EOF and overrun; cancellation at every chunk/poll; source buffers zeroed; exact-byte/hash equality with the old independent concatenation oracle; assert peak retained byte budget does not exceed destination plus one bounded page.

## Browser document file (not on the confirmed gate path)

`🏪️store/🌐️browser-store/📚️library/🟦️.ts` accumulates all blob byte arrays and the archive, builds a Blob and materializes its complete `arrayBuffer` before returning a Uint8Array. `📄️files/🟦️.ts` then creates a Blob for download. This implies at least an additional full document-sized materialization, although Blob internal backing and its actual RSS are browser-dependent. Confirm the gate reaches this particular document-download route before attributing the peak to it. A Blob/stream based file interface should serialize header and parts incrementally with backpressure, preserving deterministic byte layout, size limits, cancellation and retention until save completion. Fixtures should compare independently decoded byte-for-byte output for empty, multiple and shared blobs and large lengths; inject read/write errors and cancellation between parts; enforce a fixed bound on concurrently held parts.

## Guest composite

`✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧩️composite-and-media/🧵️prepare/🦀️.rs` owns preparation copies of source pixels before the banded compositor; the earlier `export-memory-2026-12-28.md` documents their sizes and retirement. A source lease keyed to immutable revision, retained until funded close and invalidated on stale source, can remove these full copies; exercise edits, cancellation and retirement at every turn with pixel parity. This requires an ownership design, not an unchecked borrow.

Next measurement must sample browser process identities and memory across merge, export and cleanup, plus V8 heap/external and Wasm linear memory. The above allocations are established by source; their contribution to the observed peak and whether lifetimes overlap is not established.

## Actual acceptance path

`site/raster-release-browser.ts` `verifyLargeEdit` uses File → Export PNG before and after the edit, undo, redo and reload. The input fixture is now generated outside Chromium, served by a route, and picker references are released after saving. `readSnapshotPack` is called by linked-document reads, not by this PNG gate; `browserLibraryV1.file` is a document download, not the PNG gate. Neither proposed TS optimization has been shown to reduce the failing run and no product changes were made. Guest source copies above are on the Raster composite path, but do not alone explain the browser-tree peak.

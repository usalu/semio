# 🗜️ Storing less: what fills the cache (29 December, 06:15 to 06:25)

Scripts beside this page: `follow-uploads.py`, `dropped-unread.py`, `what-is-in-a-library.py`, `compress-sample.ts`. All read only on the cache.

## Measured

- The index names 25.6 GiB of content (blobs that two entries share are counted twice). 19.4 GiB of it are compiled Rust libraries.
- The files of 50 to 230 MB are the libraries of the viewers and editors of the norm extensions (`semio_hub_norm_…_viewer`, `…_editor`). One change below them makes all of them new.
- What the 16 largest consist of (3.1 GB): debug information 36 %, symbol names 32 %, metadata and index 16 %, code 9 %, relocations 4 %, constants 3 %. The profile is already at `debug = "line-tables-only"`.
- zstd, level 1, one thread, on the loaded hub (load 50 to 56, so the speeds are low values):

| Kind | Sample | Size left | Compress | Decompress |
|---|---|---|---|---|
| Libraries above 50 MB | 4, 657 MB | 8 % | 126 MB/s | 346 MB/s |
| Libraries 10 to 50 MB | 10, 168 MB | 10 % | 257 MB/s | 278 MB/s |
| Libraries 1 to 10 MB | 10, 39 MB | 14 % | 458 MB/s | 182 MB/s |
| Metadata | 10, 18 MB | 38 % | 177 MB/s | 870 MB/s |
| Executables | 10, 120 MB | 23 % | 65 MB/s | 98 MB/s |

- Level 3 wins 1 to 3 points more and is no gain worth its time.
- Our server refuses compressed blobs today (`remote-execution/🖥️server/🟦️.ts:79` and `:128`), although the protocol has a place for them.
- Of 28.5 GiB that were in the index at 21:48 and dropped since, 13.0 GiB were never read (46 %). Above 50 MB it is 85 %.

## Inferred

- Applied to the whole index, about 17 % of the bytes would be left (4.4 of 25.6 GiB; files below 1 MB are assumed at 40 %, not measured).
- The cache would write roughly a fifth of what it writes now, and the same disk space would hold about five times as many results, so fewer would be dropped before they are read.

## Not known

- What compression costs the workers: it is one core for 0.5 to 2 s per large library, on the machine that has just compiled it.
- How often a stored blob is used on the hub itself by a cheap file copy. Each such use would become a decompression.
- Speeds on a quiet machine.

## Second finding: pieces of live output

- 101,800 of 137,600 index entries have no declaration. In a sample of 8,487, 98 % are pieces of the live output of remote commands (`checkout-test-chunk`), from at least 278 commands since 27 December.
- They hold only 0.9 GB, but they are three quarters of the index: each pass, each snapshot (64 MB) and the memory of the index carry them.
- Nobody needs them once the command has ended. They have no end of life today.

# 🗑️ What the cache stores and nobody reads (28 December, evening)

All figures are measured on the hub, read only. Scripts: `never-read.py`, `unread-bytes.py`, `keep-index-sizes.py`.

## What is still there (index up to 21:48, entries stored more than two hours ago)

| Kind | Entries | Unread | Content | Unread content |
|---|---|---|---|---|
| Rust units | 7,595 | 19 % | 19.64 GiB | 2.35 GiB (12 %) |
| Stage outputs | 20 | 60 % | 0.67 GiB | 0.49 GiB (73 %) |
| Graphs | 2,372 | 6 % | 0.26 GiB | 0.17 GiB (64 %) |
| Entries without a declaration | 24,640 | 100 % | about 0 | about 0 |

- By size, 15 entries above 50 MB hold 0.94 GiB of the unread content; the 3,230 entries from 1 to 50 MB hold 1.81 GiB.
- These are survivors: the collection drops unread entries first. The share of unread content among everything written is therefore higher, and not known yet.

## What was written in the last hour and is still there (21:54, sample of 38 of 256 folders)

- 2.53 GiB in the sample, about 17 GiB scaled to the whole store, about 5.6 MB/s.
- Compiled Rust libraries 64 %, compiler metadata 30 %, everything else 6 %.

## What follows

- A rule "do not upload" for one kind would win little among the survivors: at most 3.0 GiB of 20.6 GiB. No rule is proposed on this basis.
- The open question is the content that was dropped. A drop record states only the size of the result, not of its content. `index-sizes-2148.tsv` in `rce-logs/20261228` keeps the content size of every entry of 21:48; compared with the drops of the following hours it gives the dropped, never read bytes by kind and size.
- The rule is decided after that comparison.

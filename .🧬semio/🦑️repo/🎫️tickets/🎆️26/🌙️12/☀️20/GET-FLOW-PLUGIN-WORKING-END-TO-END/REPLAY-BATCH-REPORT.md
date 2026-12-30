# Replay batch owner

The draft batch retains at most 4,096 stable-address source slots and declares at most 128 MiB of original bytes. Each frame has the store's 64 MiB limit, is populated and sealed in order, and remains individually transferable to the existing controlled retirement owner. Covered indices are recorded in ordinal order and returned in slices of at most 256. The caller must advance every transferred controlled retirement to completion and prune the emptied registry before releasing the batch.

The language-neutral extent cases in `replay-batch.json` were evaluated by the independent `replay-batch-oracle.mjs` predicate after Zod validation: all 10 cases passed. The Rust fixture test and integration remain uncompiled and unexecuted during coordinated work. Neither result proves mounted witness correctness, cancellation, full retirement or end-to-end release readiness. The ingress owner is responsible for those paths and for advancing transferred controlled retirement owners.

SHA-256 at report time:

- `replay-batch.rs`: `7e48b017b16b50cbd5d8de603d8d52065858e231dee60272589b6e1e1a45a8d1`
- `replay-batch.json`: `1d5ed1252620c43ad7fcb9a3b85157e8f6f74363a098a020eb1b15f74b06c63a`
- `replay-batch-oracle.mjs`: `9ca69d49f37c8daf6236d5e502d43808ddf3f2197e71ff4c2269bdcf26f3bae6`

# Scoped cache recovery audit

At 03:52 UTC on 2026-12-28, `repo cache gc --area=rust --dry-run --language=en` completed as run `20261228T035245753Z-23775-p3p5xw`. It would remove **0 entries, 0 bytes**: no stale compiler temporary files, incremental sessions, lanes, ticket target directories, or superseded published outputs. Both observed compiler lanes were held by running compilers. It observed 6.5 GiB free in the existing compiler image, which is not the same as host free blocks or proof that the pending build will be admitted.

The products dry-run `20261228T035245753Z-23774-8fjdop` printed 0 entries and 0 bytes and kept source-cut products because the image was in use. Its exit was 1 with `quiescent-pre-pin-cache-storage-admission-required`, and the extended command was stopped; its result is incomplete, not proof that no product could ever be collected. The 2.61 GiB products quota excess printed in the plan is a budget figure, not an enumerated reclaim or a promise of host blocks.

The existing compiler mount reuse path and its admission limitations remain as documented in `disk-admission-b1e3.md`. No cache deletion, detach, or shrink was performed.

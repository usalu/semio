# Grow the retained Rust image in place

The repository declares the public target `repo-cache-reset:cache-grow-rust`, whose exact command is `repo ./📜️script.ts grow rust` in the cache reset project. Once all image holders have released, the managed invocation for a desired 6 GiB free *inside* the existing Rust image is:

`SEMIO_MACHINE_STATE_DIRECTORY=/Users/ueli/Library/Caches/semio/state/3f08bbea SEMIO_LANGUAGE=en SEMIO_IMAGE_GROW_MINIMUM_FREE_BYTES=6442450944 repo run repo-cache-reset:cache-grow-rust`

An optional `--output=stream` is accepted by the native recovery route. The environment value is a positive byte count of the desired free space, not a target image size or delta. With the last measured 3.46 GiB free, the plan requires approximately 2.54 GiB extra and aligns to 1 MiB; the actual current free space is remeasured under the exclusive image lease. The target emits a JSON outcome `grown`, `held` or `declined`; it takes one nonwaiting exclusive lease, so `held` means retry only after the remaining holders close. It detaches, resizes and reattaches the existing backing, then updates its receipt. It is not the `regrow` recreation/retirement route, a new lane image, or GC; existing image contents and the warm Cargo lane are intended to survive.

The Rust grow policy retains at least 24 GiB of host free space (or 5% of the host volume, whichever is larger), plus the operation's 64 MiB initial margin, and caps the image at 32 GiB. The last host sample of about 29.96 GiB free suggests this request may fit, but the operation rechecks actual free space, capacity, original mount and lease; it can still decline. Do not infer success until its outcome and post-growth status are observed.

Relevant ownership implementation: `growElasticImageInPlaceV1` and `recoverRepositoryRustPassStorageV1` in `⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/♻️reset/🧰️maintenance/🟦️.ts`; target registration and argument tests are in `🏗️build/🚀️bootstrap/⌨️cli/🧪️tests/💽️image-recovery/grow.test.ts`. No command or mutation was performed in this assessment.

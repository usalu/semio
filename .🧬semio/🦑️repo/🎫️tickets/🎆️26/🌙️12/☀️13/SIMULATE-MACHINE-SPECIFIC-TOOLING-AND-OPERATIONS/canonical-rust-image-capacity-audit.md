# Canonical Rust Image Capacity

The managed grow owner is `repo --language=en doctor --grow`, with `SEMIO_MACHINE_STATE_DIRECTORY=/Users/ueli/Library/Caches/semio/state/3f08bbea` for this checkout. Its read-only `--grow --dry-run --json` selected the Rust image. The reported `addedBytes: 0` is the dry-run convention, not a measured zero-byte growth. The real pass takes the image's `native-fixed-image:<canonical directory>` exclusive lease with one nonwaiting attempt. If a live holder owns it, it returns a held/skip result rather than detaching or resizing; it also considers declared Rust shards in a real pass. No mutating grow was run.

`repo cache gc --area=unit-cache --reclaim=1GiB` is the documented owner-side collection path to target eligible cached units. It protects held/recent entries and may not meet the target; `--dry-run` is available. The image compaction step requires idle exclusive ownership and returns unused backing blocks to the host; it is not equivalent to adding free capacity inside an already mounted image. The active lane must never be manually deleted or detached. The user of the active editor build can decide when a managed grow or collection is appropriate.

The observed planning shortfall was approximately 347 MiB (5,794 MiB available against 6,141 MiB expected), but growth eligibility and free space may change before the owner runs. No cache collection, mount operation, manual deletion, or heavy build was performed in this audit.

## Exact requested-free-space owner

The bootstrap selector recognizes `repo run repo-cache-reset:cache-grow-rust` with `SEMIO_IMAGE_GROW_MINIMUM_FREE_BYTES` set to a positive safe integer and the intended absolute `SEMIO_MACHINE_STATE_DIRECTORY`. It checks the authored target before issuing the resource control to `runRepositoryElasticGrowV1`; invoking the underlying script as a nested command does not confer that owner provenance. The owner takes a nonwaiting exclusive image lease and reports `grown`, `held`, or `declined`. It cannot safely force a resize through an active holder. This is a source audit; no grow was run.

## Workspace reclaim diagnostic

`repo run repo-cache-reset:cache-reclaim-wait-rust` is the authored Darwin Rust-specific reclaim selector. With workspace machine state it targets the workspace image, not the separate canonical home image. It uses a queued exclusive image lease, validates backing identity and writer proof, and reports bounded phase/error details; pressure or eligibility disappearing ends the opportunity. The generic `reclaim-failed` receipt alone hides the native failure. The workspace Rotary compiler is active, so do not initiate an exclusive reclaim until its owner finishes. No reclaim was run in this audit.

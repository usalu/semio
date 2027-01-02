# Draw image integrity and preview release evidence

## Coverage

- The native Draw-owned envelope loader now verifies each original in 256-byte paid steps before publishing the decoded snapshot. This is the snapshot decoder used by the Draw editor and viewer for envelope VCS genesis. Cancellation, stale authority, and asset mismatch leave the original snapshot private for the normal retained retirement path.
- Native scene preparation verifies the original before opening the shared original or paged-pixel cache. The cache interface requires an asset-specific verification result. Raster refinement compares the baseline content key with the checked candidate. The native picker renders thumbnails from the current published scene. Its signed English and German journey now checks the same original appears in both pattern pickers after opacity changes and that stroke opacity survives undo and redo.
- The TypeScript owned scene checks the actual base64 source in bounded turns and isolates decoded pixels by source object. Non-scene original readers get bytes from the requested asset, so separate assets with the same claim cannot exchange data. See [TypeScript scene verification](ts-scene-asset-integrity.md) and [original-byte isolation](ts-picture-original-isolation.md).
- The native vector accessor returns its own borrowed asset's bytes in a fresh owned buffer when it has no checked scene identity. The verified scene cache still shares its originals. Raster-only preparations recheck file bytes when reusing verified baseline pixels. The extra source-copy and hash work has not been measured at production-size images.

## Verification

| Check | Result | Receipt |
| --- | --- | --- |
| TypeScript scene behaviors, ownership, cancellation and cache isolation | 130 cases passed | `20270101T070950807Z-55428-xy97li` |
| TypeScript picture and owned scene adapter suites | 52 cases passed | `20270101T070916618Z-9378-l5e85x` |
| Independent image identity fixture with Python/OpenSSL | All six verdicts match | `20270101T071142567Z-5842-jczdz0` |
| Second valid source with identical dimensions | Sharp fixture generated and independently hashed | `20270101T070950807Z-55429-86s9l6` |
| Draw repository limits | Zero overages | `20270101T070751632Z-94424-vewown` |
| Native Rust source grammar check | Ten files, three unchanged grammar diagnostics in scene preparation | `20270101T071128301Z-85782-vd9jak` |
| Signed browser journey | Node syntax check passed | `20270101T071128300Z-85781-cgszzy` |
| Release source policy | Six tests passed | `20270101T070751760Z-94422-pi7qoy` |

Native tests cover snapshot publication without fuel, verified cache invalidation for altered bytes carrying the old claim, and refusal to reuse raster baselines for a different valid original. These are authored tests awaiting native execution. The managed envelope test observation reached its 300-second timeout without a test result. The grammar check does not establish type checking or native behavior.

The Layout embedded typed-member route opens through a separate framework receiver. Its prepublication verifier is in progress. The standalone cold codecs and SQLite reconstruction also have separate entry points, with product reachability documented in the [snapshot admission trace](draw-snapshot-admission-trace-jan01.md). The native scene and owned envelope tests do not establish coverage for all such producers. The separate TypeScript document validator integration is in progress.

## Pages gate

All five managed release processes were live at 07:11 UTC (`20270101T071142567Z-5842-jczdz0`). Native and Vite were waiting on memory admission. Candidate staging, signed browser acceptance, and Pages promotion remain chained to successful producer receipts. The Pages checkout holds preview manifest SHA-256 `1365884227722bb18a5231975555ee53447bded18a2641b3050d2638d3134e8e`. No commit or push was performed. See [release stages](draw-pattern-opacity-implementation-jan01.md#release-gate).

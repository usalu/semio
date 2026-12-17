# G1 notes
- Budget mirror re-exports trimmed to existing members.
- Deleted cache-gc `drain` (image drain), `rust-scope` test and json, `host-areas` watermark test, `cacheSelectedImagesV1`/`CACHE_IMAGE_ORDER_V1`, `elasticImageSizeAdmittedV1` (TS + Rust status twin; `recreate` is now always false), `pinHostFreeBytesForSizingV1` use in private-repository.
- `🛌️idle` and bootstrap-cli `cache-image` were already clean.
- Left: `createCacheImagesV1`/`cacheImageReaderOfV1` naming in the cache-gc runner (shared-read abstraction, not dangling).

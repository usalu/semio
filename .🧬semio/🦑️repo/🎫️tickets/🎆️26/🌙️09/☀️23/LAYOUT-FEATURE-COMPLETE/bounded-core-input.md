# Bounded compressed core input

Restored the missing browser distribution owner consumed by both direct gzip and shard worker loaders. Its self-contained stream adapter emits compressed bytes in at most 64 KiB pieces on downstream demand without a total core limit; it forwards cancellation and errors to the original reader.

The neutral vector and Node zlib oracle verify byte preservation and gzip roundtrip, including the serialized worker function. Tests also cover demand, cancellation including pending reads, and source errors. Existing core and shard tests pass (run 20261226T184922915Z-29779-lp5xmj); extended focused tests pass (run 20261226T184946827Z-30945-01fmrz).

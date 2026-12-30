# Missing browser modules

Restored the self-contained compressed core stream adapter. It validates byte chunks, emits at most 64 KiB per pull, preserves backpressure and forwards cancellation. Its focused tests passed for gzip round-trip using the independent Node zlib encoder, bounded chunks, cancellation and non-byte rejection (2 tests). The chunk limit does not impose a total stream size limit.

Restored ordered plugin group steps using the existing on-demand install wait/retry contract: in-flight steps wait for ownership release, failure or refusal stops subsequent steps, and cancellation is reported. Focused tests passed (2). Both files were created exclusively to protect concurrent edits.

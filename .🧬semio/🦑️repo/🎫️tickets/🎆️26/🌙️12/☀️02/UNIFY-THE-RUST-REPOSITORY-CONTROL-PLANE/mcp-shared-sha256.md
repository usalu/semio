# Shared SHA-256 for MCP

The Rust MCP digest functions now use the repository's existing zero-runtime-dependency hash crate. The shared implementation reads complete 64-byte blocks directly from the input and pads a fixed 64-byte buffer. It selects hardware SHA instructions at runtime where supported and retains its portable implementation for other platforms. The new Cargo edge points to this first-party crate. The MCP event preimage, JSON rendering and public digest results are byte-for-byte unchanged.

## Independent checks

The locked Rust MCP suite passed 37 tests. The new padding fixture covers 16 lengths, including the 55/56-byte and 119/120-byte transitions, exact block lengths, and two inputs at or just above 1 MiB. Rust checks both the raw digest and lowercase hex API. A Python hashlib oracle independently checks all 16 vectors and reconstructs all seven canonical records in the existing event fixture. Rust commits the same inputs through the actual event log, matches the expected JSONL bytes and replays the result successfully. [Independent verifier](./verify-mcp-sha256.py)

The shared hash crate's 14 existing tests also passed when run against its real source through an isolated Cargo manifest. This covered SHA-2 oracle parity and direct hardware-versus-portable compression on the host. The root workspace treats this crate as a dependency, so the isolated manifest supplied its original test oracles.

## Raw digest cost

Measured on Apple Silicon with SHA-256 instructions available using the pinned Rust compiler and optimized builds. The benchmark allocates its input before measurement and records the largest heap allocation requested by the raw digest call. Values are medians of seven samples.

| Input per digest | Iterations per sample | Previous | Shared | Largest heap request, previous → shared |
| --- | ---: | ---: | ---: | --- |
| 256 bytes | 100,000 | 81.810 ms | 9.818 ms | 512 B → 0 B |
| 8 MiB | 12 | 266.558 ms | 39.251 ms | 16 MiB → 0 B |

The benchmark compares the former MCP source built before the edit with the new MCP entrypoint. Both emitted the same digests. These timings isolate hashing. The hex convenience function still allocates its 64-byte output, and server throughput includes event rendering and transport. [Benchmark source](./bench-mcp-sha256.rs)

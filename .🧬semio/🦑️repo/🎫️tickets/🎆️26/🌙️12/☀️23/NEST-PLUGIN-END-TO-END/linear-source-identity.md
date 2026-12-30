# Linear source identity

The v1 source hashes the domain `semio.nest.linear.v1` followed by a zero byte, then ordered curve count and coordinates, ordered element count and rows, and gap. Counts and UTF-8 byte lengths are unsigned 64-bit big-endian; copy is unsigned 32-bit big-endian; coordinates, pin and gap are the big-endian IEEE-754 binary64 bits with signed zero normalized to positive zero. Each pin has a one-byte absent/present discriminator. The digest is lowercase SHA-256 hex prefixed `linear-v1:`. This records every authored linear field and preserves sequence and treats signed zeros equally.

The language-neutral vectors are `linear-source-vectors.json`. `linear-source-oracle.py` recomputes them independently using Python hashlib and struct. Rust assertions use the same expected vectors. This identity is a prerequisite only: result staging, sealing, persistence, history and end-to-end reopening remain unimplemented.

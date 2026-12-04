# Recorded source verification

The installed repository executable compares the physical files a command recorded in its sealed checkout with the corresponding live files. It uses the same bounded Rust content reader as action cache keys. Each request admits up to 1,024 paths. A missing file stays absent. A changed file produces a changed verdict. Failure to verify a required fresh snapshot propagates to the caller, and the lane lease is released even when verification fails.

The independent SQLite and Python corpus covers 1,032 paths including links and missing files. In the measured warm run the native reader took 105 ms against 301 ms for the streaming reference. The installed public typecheck passed with zero diagnostics on a fresh cut containing 180,408 files. Its profile identified two native verification reads of eight paths each.

The same run hashed the complete source cut in Rust. On a separate immutable 180,386-file cut, three native projections took 97.5, 94.9 and 95.3 ms. The host implementation took 600.7, 576.5 and 615.7 ms. The two implementations and Python hashlib agreed on every run. Measurement excludes opening the comparison harness and preloading its host-side input map. The native timings include opening and parsing the sealed file and starting the executable. Unicode supplementary-plane and high-BMP paths are ordered by UTF-8 bytes.

The macOS release executable has SHA-256 `0bccb0faf2f885cebff58eba48e1ab33bdee62b9ee3063f3b1cda296f59dcb20`. Its source inventory crate also passed Windows GNU cross-compilation.

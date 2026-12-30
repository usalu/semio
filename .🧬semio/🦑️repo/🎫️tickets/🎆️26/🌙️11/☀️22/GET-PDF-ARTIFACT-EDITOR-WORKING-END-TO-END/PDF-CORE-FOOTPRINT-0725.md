# PDF core startup size and lossless packaging candidate

The sealed milestone editor core delivers 30,395,259 gzip bytes and expands to 218,474,095 Wasm bytes. A streaming section walk recorded 199,648,468 code bytes in 511,513 bodies and 17,437,777 data byte payload. The only custom section is the 92-byte producers record. Removing debug or name sections cannot materially reduce this artifact. A separate direct check of each compressed module's gzip trailer agreed with all three streamed decoded lengths.

Pinned Bun 1.4.2 reproduced the shipped gzip bytes and SHA-256 exactly at level 6 when fed the same 64 KiB input chunks. At level 9 the same decoded core measured 29,017,311 bytes, 1,377,948 bytes lighter (4.53%). A streaming round trip independently decoded the smaller stream back to the same 218,474,095 bytes and SHA-256 `83ab6636f9cfc3565ec63ee0f659544eccb20ebfac45447d9de73be756d861d4`. No 218 MB intermediate file was written.

| Bun gzip level | Compressed bytes | Observed stream time |
| --- | ---: | ---: |
| 6, exact milestone | 30,395,259 | 1,045 ms |
| 7 | 29,400,768 | 1,319 ms |
| 8 | 29,287,064 | 2,722 ms |
| 9 | 29,017,311 | 2,802 ms |

The timings are individual observed encode-and-read probes with an active build on the host. A separate level-9 encode/decode probe took 2,575 ms, and runtime impact still needs paired browser runs. The current browser loader already uses stream decompression and WebAssembly.compileStreaming, and later worker activations may reuse a compiled module through the generation-aware seed path. See [the loader trace](CORE-LOADER-CRITICAL-PATH.md).

The one-option encoder change is mounted in the shared browser package assembler. It preserves the compressed format, bounded streaming, cancellation and exclusive output. Both package tests pass and exercise the real generated loader over HTTP and from disk. The language-neutral fixture declares the gzip maximum-compression header. A separate call to the mounted compressor produced a 56-byte fixture whose header and exact 36 decoded Wasm bytes passed Python's gzip reader. The installed milestone keeps its original encoding. A fresh sealed assembly from verified Wasm and cold browser measurements are pending.

The bridge derives each core request's h query from the first 32 hex characters of the canonical component Wasm receipt digest. Changing only gzip encoding leaves that logical module identity unchanged. A warm cache can therefore keep using the previous valid encoding, while a cold request observes the newly published transfer size. The site seal and core proof independently bind the actual compressed bytes for each static publication.

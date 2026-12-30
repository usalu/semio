# Shard worker streaming guest memory grant

The shard worker now imports and embeds `grantWasmMemoryStreamV1`, wrapping the decompressed or packed response body in a wasm MIME response for `WebAssembly.compileStreaming`. The existing ungranted packed-byte path remains intact; stream cancellation propagates to the source. The previous missing `setWasmMemoryMaximumV1` import and its whole-body `arrayBuffer()` allocation are removed from the granted compile path.

The 256 MB managed grant suite passed six tests and 23 assertions, including one-, two- and seven-byte input chunks, actual WebAssembly memory ceilings and cancellation. The generated-worker source test passed one test and five assertions for import, streaming wiring, absence of the old buffered path and JavaScript syntax. No browser, Rust compiler or production build was launched.

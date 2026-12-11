# WGPU full gzip stream diagnosis

The full existing activated Sourcing Slabs core wasm was served through the actual file-serving implementation, transpiled in memory. An ephemeral server listened only on loopback; a client bound to a private local address exercised the genuine non-loopback peer decision. Each response was consumed incrementally through gzip decompression and SHA-256 without a full-file buffer.

Pinned Node returned HTTP 200 gzip, 7,986,362 encoded bytes, and 57,323,875 decoded bytes. Pinned Bun returned HTTP 200 gzip, 9,958,265 encoded bytes, and the same 57,323,875 decoded bytes. Both streams completed and both decoded digests matched the publication transpile receipt: `2370cb52281e7b51b0a2b63c0e03e115b4bfbac21fadf179dc1cb396915ab739`. Different encoders need not produce identical compressed bytes.

The initially reported truncation was traced separately to attempting decompression of a bodyless HTTP 304. This successful 200 reproduction does not establish a browser test or measure remote network performance. The listener and temporary script were removed, and no production changes were made.

# Large JPEG sources: what is written (nothing compiled or tested)

Apply in this order on the 05:33 freeze: `jpeg-row-streaming-on-0533.patch`, `jpeg-row-streaming-law-on-0533.patch`, `jpeg-reduced-source-on-0533.patch`.

- **Streaming**: sequential files whose one scan carries every component hold one row of minimum coded units; progressive and multi-scan files keep the whole planes as before. Law: streamed = whole-plane bytes at 1, 1/2, 1/4, 1/8.
- **Reduction** from the header, never below the kept extent. Sequential JPEG up to 50 MP; everything else stays at 16,777,216 pixels.
- **File limit 47 MiB**, not 48: the base64 payload of 48 MiB is 37 bytes above the browser's 64 MiB release and could never be freed.

## Size limits a 47 MiB file passes
| limit | value | state |
| --- | --- | --- |
| `import_png::MAX_FILE_BYTES` → `MAX_PAYLOAD_BYTES`, `RAW_BYTES`, `import_maximum_bytes` | 47 MiB → 62.7 MiB | raised in the patch |
| raster `MAXIMUM_ENCODED_BYTES`, decoder `max_bytes` | 64 MiB | fits |
| browser self-issued release / copy / capacity | 64 MiB | payload fits, barely |
| `COMMAND_MAXIMUM_BYTES` (8 MiB), `IMPORT_CHUNK_BYTES` × 128, natural file action `maximum_bytes` | — | **not checked**: which of these the file passes through |
| guest memory / document budget | 1 GiB | not summed: 62.7 MiB payload + 47 MiB bytes + up to 48 MiB RGBA |

## Open
- Device limit below 1 GiB is not tied to the grant.
- The 16 MiB figure may be pinned by tests and by the picker's `max_file_bytes` texts.
- No third-party oracle that reduces in the transform (libjpeg `scale_denom`) is in the dependencies; the law compares reductions with our own whole-plane decoder and, at 1/2, with a box-filtered third-party decode.
- PNG row by row, chunked progressive coefficients, and the cancel law: not written.

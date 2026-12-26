# Limits on the path of a picked image (read on the 05:33 freeze; nothing run)

Raster declares no natural file action, so the file takes the bounded route: picker → data URL → chunked import staging → assembled payload → command → base64 ingress → decoder.

For a 47 MiB file (payload 62.7 MiB):

| step | file | constant | value | must change |
| --- | --- | --- | --- | --- |
| picker | `🎮️commands/📥️import-png` | `MAX_FILE_BYTES` (effect `max_file_bytes`) | 16 MiB | **yes, 47 MiB** (in `jpeg-reduced-source`) |
| chunk size | `🎞️media-jobs` / `🗄️file-open-import` | `IMPORT_CHUNK_BYTES` | 32 KiB (≈2,006 chunks) | no |
| staging extent | app `import_maximum_bytes("importPngFile")` | `MAX_PAYLOAD_BYTES` | follows `MAX_FILE_BYTES` | no (follows) |
| staging default | `🎞️media-jobs` | `IMPORT_STAGING_MAXIMUM_CHUNKS` 128 | 4 MiB | no: not used by this action |
| command pages | `📥️ingress` | `COMMAND_MAXIMUM_BYTES` 8 MiB, page 4 KiB | per command: one chunk each | no |
| tool raw bytes | `📂️file` | `RAW_BYTES` | `MAX_PAYLOAD_BYTES` + 64 KiB | no (follows) |
| release of the payload string | browser grant | 64 MiB | 62.7 MiB fits (48 MiB file would not) | no at 47 MiB |
| base64 output / decoder input | `🪜️base64` | `MAXIMUM_ENCODED_BYTES` 64 MiB; decoder `max_bytes` ≤ 64 MiB | 47 MiB | no |
| reducer output | `📂️file` | `OUTPUT_BYTES` 16,777,216 × 52 | holds the kept image (≤ 4.19 MP) | no |
| guest memory | — | 1 GiB | payload copies ≈ 125 + bytes 47 + reduced RGBA ≤ 48 + kept 17 MiB | no, by estimate |

**Not settled by reading:** whether the assembled payload is copied more than twice inside the guest, and the time of about 2,000 chunk dispatches.

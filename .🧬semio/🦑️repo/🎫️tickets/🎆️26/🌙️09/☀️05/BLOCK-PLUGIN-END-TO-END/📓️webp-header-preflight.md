# Bounded WebP picture preflight

The picture header reader recognizes RIFF WebP VP8, VP8L and VP8X dimensions from its 33-byte prefix, checking declared RIFF and chunk extents, reserved bits and frame signatures. The existing bounded WebP EXIF orientation reader remains responsible for orientation.

Verification: repository-policy Vitest picture-limit owner suite passed 22/22, including sharp-generated lossy, lossless, extended and oversized EXIF fixtures (run 20261229T142439892Z-95980-vle6gp). Bun header tests passed 9/9 including corrupt framing (run 20261229T142218910Z-66170-yfuhk1); orientation tests passed 8/8 (run 20261229T142247888Z-72220-2kcqaw). Sharp provides the independent image oracle.

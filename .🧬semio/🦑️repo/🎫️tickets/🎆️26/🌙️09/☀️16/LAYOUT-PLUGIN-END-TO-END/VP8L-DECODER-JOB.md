# Funded Simple Lossless WebP Decoder Job

WebpDecoderJob composes RIFF framing, the VP8L header and supported transform prefix, five real simple or normal Huffman descriptions, owned literal/backreference/cache reconstruction, and optional subtract-green. It owns phase state without unsafe self-references while exclusively borrowing caller-owned source, five rosters, pixel output, and a fresh matching cache. It supports paid finish and abandon. Extended containers, predictor/color/index transforms and meta images are explicitly refused.

The neutral `🧪️tests/🔣️decoder.json` cases are complete simple RIFF files. Sharp independently decoded both the four-pixel cache/backreference collision and six-pixel subtract-green image. The single-job regression parses all actual descriptions, produces the same pixels, checks denied/cancelled turns, and returns table custody. The prototype suite passed 35/35 on 2026-12-12 (run 20261212T222808949Z-36752-6tzz01); later source and publication seams passed 37/37.

The common ImageDecodeJob does not yet admit WebP: its source and raster buffers are owned inside the same movable job that would need to retain the decoder's borrows. The separate normal-entry custody report describes the remaining workspace, grant, and retirement work.

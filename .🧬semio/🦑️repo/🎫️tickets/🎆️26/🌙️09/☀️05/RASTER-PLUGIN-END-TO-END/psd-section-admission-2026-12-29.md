# Borrowed PSD section admission

The codec now exposes `PsdAdmission`, which validates the fixed header against the configured file and dimension limits, borrows the original input, and admits one counted colour, resource or layer span per call before exposing the remaining composite span. It reads only fixed-width fields, performs no allocation or variable-size scan, and retains the original byte lifetime. PSD layer lengths use four bytes and PSB layer lengths use eight. An unsuccessful section turn leaves its cursor unchanged.

The ordinary decoder consumes the same owner, advancing it only after the preceding palette, resource or layer parser succeeds. This preserves the established diagnostic ordering instead of prechecking later spans. The old metadata and pixel planning inside `PsdDecoder::new` remains synchronous and allocating; the admission cursor is only a prerequisite for funded ingress, not a Raster bridge or complete metadata validation.

Ten language-neutral PSD/PSB valid and truncated extent vectors passed an independent Python `struct` oracle (`20261229T193924155Z-31056-8gf7x7`). Rust laws check borrowed original spans, configured file limits and resource-error precedence over a later layer truncation. These new laws and full decoder regressions await a real decoder harness run.

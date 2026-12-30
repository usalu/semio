# ⭕ AC1018 CIRCLE and ARC frames

Added a standalone typed R2004 CIRCLE/ARC writer and shared the restricted common-field profile with the existing LINE writer. It preserves finite compressed coordinates, radius, thickness, extrusion and ARC angles. Unsupported common metadata and nonfinite or negative-zero compressed numeric fields are refused rather than normalized. The whole-file guard remains intact.

The neutral r2004-curves.json fixture contains complete CIRCLE and ARC frames. Independent JavaScript parsed their bit fields, layer-handle boundary and CRC. A Rust regression compares exact bytes, reads typed bodies with the existing R2004 reader and checks unsupported metadata and numeric refusal. The existing LINE regression continues to cover the refactored common profile. No native test has passed yet.

Remaining full-file work includes other object families, R2004 Header, version-aware auxiliary semantics, section assembly and independent whole-file round trips.

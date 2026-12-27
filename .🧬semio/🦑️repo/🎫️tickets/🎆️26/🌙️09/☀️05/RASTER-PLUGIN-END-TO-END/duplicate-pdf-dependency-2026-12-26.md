# Duplicate PDF dependency, 2026-12-26

The semio image export Cargo manifest contained identical PDF and SVG `workspace = true, optional = true` declarations both inside and immediately outside its generated Capability Dependencies block. Removed only the two outside declarations; the generated entries and default feature links remain.

Python `tomllib` and Bun TOML both rejected the previous file and both parse the corrected file. Both confirm PDF/SVG remain optional workspace dependencies linked to their respective features; Python also checks both remain default features. No compiler was run.

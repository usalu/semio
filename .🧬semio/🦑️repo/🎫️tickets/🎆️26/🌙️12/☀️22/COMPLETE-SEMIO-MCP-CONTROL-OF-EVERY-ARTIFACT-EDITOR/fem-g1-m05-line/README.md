# 🏗️ FEM files as they were in live before 2026-12-23 15:50

The seven files marked `replaced` in `index.json` were exchanged for the reduced versions of the build copy, because these texts call code that only g1-m05 has (blocker g1-m14-581). `index.json` holds path and sha256 of every file. To bring the full line back, g1-m05 publishes its FEM and scene folders; these texts are the callers it was built from.

Missing until then: 3D surface export frames, the analysis ToolRun entry (2D and 3D), 3D geometry import, the per-solid quality report.

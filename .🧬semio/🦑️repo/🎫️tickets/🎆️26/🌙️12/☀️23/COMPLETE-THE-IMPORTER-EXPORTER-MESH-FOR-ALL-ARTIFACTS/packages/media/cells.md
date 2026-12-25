# 🎞️ Work package media: cells

Per-plugin tables: `cells-raster.md`, `cells-presentation.md`, `cells-sequence.md`, `cells-containers.md`.

## Where we are (2026-12-24 00:00)
- All cells are written and pass `mesh-matrix.py` (source text only). **Nothing is compiled or tested.**
- Open: raster webp has no stdio leaf; space import is n/a.
- Job downloads can carry loss notices (`ArtifactDownloadOutput::with_notices`); raster uses it. Untested; no test covers the step that turns a notice into the host effect.
- Edits overwritten by g1-m17 in presentation, sequence, raster and the space manifest were merged as unions of both sides.
- Waiting: the coordinator says when to build. First build: `check -p semio-plugin --tests`, then one plugin at a time.

# One-item receiving recovery signatures

Updated 27 `ArtifactStoreOneItemPreparation` implementations across 21 files in sourcing, stdio registry tests, DAG, block 2D/3D/5D, raster, lowpoly, drawing, FEM 2D/3D, puzzle 2D/3D/5D, GIS, procedural 2D/3D, process 3D, space/home, and animate. No-op implementations accept `_body`; the drawing wrapper forwards `body` to its inner one-item preparation while its JSON receiver retains its separate one-argument API. CAD and paged-one-item were assigned to other owners and were not edited. Files were reread immediately before writing, and binary reads/writes preserved their newline bytes.

A source audit found zero remaining old signatures in the scoped exact trait implementations. No build was run, so compilation of the affected products remains unverified.

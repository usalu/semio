# Tick Law Crate Access Audit

Grid2D v1 mirror and Grid3D scene-internals unit mirror mount the fill test files under cfg(test), but reexport the fill types from external dependencies. Their observed_trace methods are cfg(test) and pub(crate) in those dependencies. Cargo builds dependencies without cfg(test), and crate-private access also would not cross the boundary; both tests therefore reference unavailable methods. Move the laws into the owning crate or provide an appropriate accessible law interface. This is a source-level finding, not a compiler result.

Graph 2D preview test package and Graph 3D schema test mirror also mount tests around external fill reexports. Their source_for_laws and visible_pulses_for_laws methods are unconditional public methods, so this specific cfg and visibility problem does not apply. No build was run.

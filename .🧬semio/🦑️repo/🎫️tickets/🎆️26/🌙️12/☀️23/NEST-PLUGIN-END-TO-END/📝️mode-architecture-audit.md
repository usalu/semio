# Nest mode architecture audit

The engine root exports planar and spatial engines, with no linear engine. Both operate independently of document and UI, offer resumable steps, warm starts, amendments and checkpoints, and audit published layouts. The spatial engine has fixed search constants LANES=4, QUANTUM=4 and STALL_LIMIT=400, with a threads setter. Existing schema rules expose a seed and work limit but not the search portfolio parameters.

The 2D and 3D snapshots model packing in stock sheets and containers. The 2D stock may have an irregular contour; the 3D stock can be a box, cylinder or mesh. Neither schema represents a target curve or volumetric subset sum. The 3D host solve maps the document into SpatialNester, steps with a yield callback, checks cancellation between steps, and reports independently verified best placements.

A clean extension gives each distinct problem an explicit schema and engine contract: curve parameterization and distance-based placement for linear elements, the existing contour stock model for planar targets where its semantics match, and an explicit volume-selection objective for the 3D subset-sum case. Expose bounded solver parameters as domain-neutral run settings, validate them at the boundary, persist them in checkpoints and include them in deterministic run identity. Preserve incremental progress and independent verification rather than mapping different objectives onto one another silently.

The repository project @semio-tech/nest-engine-rs has check and test targets. Planar and spatial engines already contain JSON fixtures, Rust tests and independent Python oracle trees. The ticket also contains earlier schema, release and readiness audits; historical results are not proof for current source.

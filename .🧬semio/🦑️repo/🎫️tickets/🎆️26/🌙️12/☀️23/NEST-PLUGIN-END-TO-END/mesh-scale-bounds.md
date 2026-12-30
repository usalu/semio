# Scaled target bounds and cage projection

`export::scaled_mesh_bounds` derives transformed extrema from authored bounds without allocating transformed vertices. It checks the same finite, positive-scale and nondegenerate-extents conditions as the schema helper and preserves exact authored extrema on identity axes. Scene bounds and export extents use this helper; export still materializes transformed geometry for its volume calculation.

The inline target cage transforms only the endpoints of the selected edges. Its bounded set retains exactly the first 600 edges in the old lexicographic order, limiting edge-set storage to 601 entries during selection. It still scans authored coordinates and indices for each projection; no retained cache or constant-time preview is claimed.

Added Rust checks comparing no-allocation bounds with full transformed vertices, identity/extreme and invalid cases, and cage sampling against the previous full-set prefix. A separately implemented three.js oracle `mesh-scale-bounds-three.cjs` passed 1,000 deterministic positive-scale point sets. This checks the formula rather than executing the Rust implementation. Native Rust tests have not run in this delegated task.

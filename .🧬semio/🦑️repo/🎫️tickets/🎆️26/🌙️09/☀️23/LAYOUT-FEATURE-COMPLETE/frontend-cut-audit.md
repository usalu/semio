# Frontend source cut audit

The distribution build command accepts exactly variant, react, and profile. It obtains the supplied playground catalog from SEMIO_PLUGIN_CATALOG, resolves the contribution and Vite config against findWorkspaceRoot(), and calls buildViteArtifact with the canonical dependency and products stores. Neither the command nor that Vite owner exposes a frontend source-cut or digest argument. The separate distribution compile owner requires the actual Original checkout and is not the same selected-variant build.

A playground renderer-source-cut route exists for retained WGPU renderers; it does not establish a frontend-only Layout React release route. A managed Cargo component snapshot also is not a Vite source authority by itself. No supported comparable pinned frontend-only command was found.

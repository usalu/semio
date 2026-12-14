# Curved Window Fill Proof

The private `curved-window-fill-proof` stage adds `OriginalIfcCurvedWindowFillProof`, using the existing curved opening proof, host index, flat cuts and curved wall profile. It uses the shared `IfcWindowFillGeometry` and `fill_geometry` implementation, retains the authored pane count, rejects a reveal setback, and binds values and retirement to the same original source. Its API follows the existing straight fill proof.

The first three Ground Bay openings use window type `wn-bay`: width 0.9 m, height 1.6 m, frame inset 0.07 m, frame depth 0.08 m and three panes. Their historical IFC fills use a 0.76 by 1.46 m glazing rectangle with 0.024 m depth. `run-curved-window-fill.mjs` passed against both SHA-pinned retained captures via IfcOpenShell, checking each source-derived frame, glazing and placement axis and rejecting changed glazing width.

The staged Rust files passed rustfmt syntax parsing. The new Rust unit test and proof lifecycle have not been executed in a build. The update manifest is `9a1451e80281585b27e04c0b4d1a22d01d34215225888eadb05cb8ca45e14ad3` against base `51ee73cd5f10cd3e33fafb0b40b4c1eb0161f36b36698073481cf53fcbcefcff`.

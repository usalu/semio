# Lowpoly cut concrete orientation

The CAD-derived forest mesh used CAD's Z-up coordinates, while lowpoly's authored primitives use Y-up coordinates. The mesh exporter now applies the proper -90 degree X rotation as the axis mapping `[x, y, z] -> [x, z, -y]`. This preserves handedness and maps the positive CAD Z top face to lowpoly positive Y.

Updated the exported mesh JSON and the standalone DSL asset together. Added a regression test that checks the vertical and depth bounds and the positive-Y top normal. The export fixture now performs the same coordinate conversion before serialization.

Asset consistency and bounds were checked with a local JSON script. The focused Rust test was started with `repo test-rust` but cancelled after more than five minutes queued; the repo reported that the compiler lane pool was over capacity (8 grants, -1563 MiB spare, 4 GiB requested lane). The TypeScript example test was also queued and cancelled when the repo warden reported critical host memory pressure. The repo graph refresh and MCP scoped exec timed out because the sealed Rust partition is missing.

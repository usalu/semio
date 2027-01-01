# Concave faces in the Energy 3D preview

Updated December 31, 2026 at 16:12 UTC.

The live SVG exporter already excluded one-vertex rings from the view box. Its independent neutral regression passed again. The 3D editor and viewer shared an unsigned triangle fan for opaque faces, fenestrations and shading. In the neutral notch fixture the fan covers a point outside the face and totals 19 m² of triangles over a 10 m² outline.

The shared scene builder now projects longer outlines on the plane selected by the dominant normal. Its Energy geometry owner calls the existing first-party triangulator through the dependency already declared in the crate. Output triangles retain the original 3D vertices and winding. Strictly convex faces keep first-corner ordering, with a direct fast path for ordinary quads and triangles. The fixture also includes reversed winding at a large translation and a self-crossing ring. This change only changes scene geometry. Concave thermal area, authored Door support and browser acceptance remain separate unfinished work.

The Three.js and Ajv oracle independently traced the old fan over the notch and verified 10 m² with the correct triangulation. The window-bay, concave-scene and SVG-preview neutral checks passed all three cases and 49 assertions in `20261231T161208660Z-56941-hewh1c`. Both source closures passed in `20261231T161208643Z-56937-japkk4`. The three Rust files parsed without errors in runs `20261231T161208713Z-56936-o2v2yz`, `20261231T161208675Z-56938-ptykq5`, and `20261231T161208642Z-56939-wn0hdk`. The schema and iterator tests do not execute the mounted Rust renderer. The native window-only waiter was replaced with the complete scene suite in session `92092`, run `20261231T161209576Z-56940-acc79o`, still waiting for managed capacity. The Energy and Stdio describe build in session `88649` and the Chromium journal test in session `61094` were also observed waiting.

Current Pages predecessor hashes

- index.html `3f8e5be5a4f872d2d2845d8cde290b7051405f713c5bc6ea9805f964998fc748`
- storage-worker.js `2cf99dd8ab2a39d5c495951c9c53f8d4622a7fbad4b9dcfe5e7dc1436a530d65`
- release.json `db7ca22c62636b31836de5bf9eeceaef56cc93a10bb92be457e77f38c4501228`

Candidate present: false

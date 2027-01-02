# SVG text run visibility

SVG text with a hidden span was imported visible; a visible span overriding hidden text was imported hidden. The same defect affected textPath, including textPath display suppression. Positioned spans additionally inherited a hidden group that prevented child visibility overrides. This is visible in Draw previews.

The shared `📝️text-visibility.json` fixture covers seven cases, including inherited visibility overrides, positioned mixed visibility, and display suppression. The TypeScript and Rust SVG document importers preserve the effective visibility of each representable text leaf and keep the enclosing text group available for explicit child overrides. The TypeScript test also checks the prepared scene. The native regression drives both streamed document and image imports using the same fixture.

Independent Chrome canvas raster oracle: `svg-text-visibility-oracle.mjs`, run `20270101T121752851Z-35420-fnnskb`, passed all seven fixtures; its separate vertical bands verify the visible and hidden positioned runs independently. Before the fix, the TypeScript fixture failed on hidden span (`20270101T121319668Z-8288-94qisf`). Full TypeScript document suite: 136 passed (`20270101T121732711Z-33132-w9d9d3`). Scoped `repo limits`: read test unit 257287/262144 bytes, near but not over; both selected units had no over-limit finding. Native compile and regression remain unverified due to the already constrained managed native admission; no duplicate native job was started.

This change does not add support for arbitrary differently styled unpositioned text runs, which the current text model/importer already approximates and reports separately.

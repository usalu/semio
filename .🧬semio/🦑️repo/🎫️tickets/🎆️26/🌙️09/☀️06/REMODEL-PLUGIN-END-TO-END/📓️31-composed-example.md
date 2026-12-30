# Authored two-dwelling assembly

The Remodel registry had four isolated component previews but no composed building example. The authored two-dwelling schematic references two windows, two doors, three prefabricated timber wall frames and six ribbed plates using translations and quarter turns in `🏠️two-dwellings.json`; `🧬️assembly.schema.json` describes the source format. The Example selector names the assembly and its component types in English and German.

RemodelingSnapshot has one result mesh and a single document placement. The selector resolves the source component references into a durable imported mesh using the same existing mesh-seeding path as the isolated components. Saving the document and exporting GLB preserve the assembled geometry, but flatten the occurrences: neither the document nor its GLB carries reusable component identity or editable instance relationships. A semantic instance artifact would require a separate schema and runtime slice. This is a schematic model, not a reconstruction or a fully detailed building.

The shared picker fixture specifies the component occurrence counts, geometry bounds and 828 triangles. An independent test validated the manifest with Ajv, built geometry from source solids with Three.js, encoded GLB and decoded it with glTF Transform; it passed the fixture counts, extents and triangles. The production selector, save/reopen and export path for this new assembly still require an integrated build and browser run.

A focused Rust test was submitted through `repo test-rust` but remained queued under memory pressure; it was canceled to avoid competing with the release build. The browser journey now includes a save/reload and second GLB geometry check, but has not yet run on a candidate containing this change.

Run `🧪️assembly-oracle.mjs` with `repo tools exec --light bun -- <path>` for the independent source/schema check. Run `🧪️component-journey.mjs <candidate-url> <ticket-generated-output>` after packing to check all selector entries, assembly GLB, save/reload and German labels.

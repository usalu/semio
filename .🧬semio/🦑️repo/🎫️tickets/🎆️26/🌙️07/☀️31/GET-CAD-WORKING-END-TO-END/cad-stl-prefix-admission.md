# CAD STL Prefix Admission

CAD Rust and TypeScript file admission accept UTF-8 BOM and leading ASCII whitespace before an ASCII STL `solid` header. The direct BRep mesh importer and exported retained-original STL decoder previously examined the first five raw bytes, so an admitted prefixed ASCII STL was routed to the binary decoder. The current CAD object import calls the direct importer; the retained decoder also participates in the exported mesh handoff.

Both paths now use the same constant-size incremental prefix state: an optional initial UTF-8 BOM, ASCII whitespace, and case-insensitive `solid`. The retained decoder still collects the same 84-byte binary header and spends bounded decode steps; it does not allocate a larger prefix buffer. A binary STL whose declared facet count exactly matches the complete byte length takes precedence even if its header starts with `solid`, spaces, or BOM. A matching zero-facet binary remains binary: the direct mesh decoder yields an empty mesh, while retained admission refuses the empty geometry. An impossible facet count with a textual `solid` prefix is treated as ASCII and rejected when its text cannot produce vertices.

The schema-backed neutral fixture covers plain, BOM, whitespace, BOM plus whitespace, 200 leading spaces, uppercase, and three exact binary header collisions. The actual live classifier failed the whitespace vector before the fix and passed afterward under pinned standalone Rust. The current actual ASCII parser preserves all three triangle coordinates and indices in the same lightweight harness. A second pinned Rust harness runs the real retained validation method and base64 quartet decoder against the same vectors, including exact zero-facet refusal; it failed before the retained fix and passed after. The stubs provide only local type/ownership surroundings and are not an end-to-end cursor or allocator test. Independent Ajv and Three.js STLLoader validated all nine fixture geometries; for Three.js the ASCII prefix and uppercase header were normalized because its own header classifier follows a narrower convention, while binary bytes were unchanged.

Owning source tests now also check real direct import and real retained decoding with one-step allocation grants and exact geometry. The four changed Rust sources parsed with the pinned compiler; the full owning Cargo tests, full actual retained cursor, component rebuild, and browser import were not run during active native work. No current-source browser STL verdict is claimed.

Light verification from the repository root, with `<ticket>` the directory containing this note:

```sh
repo tools exec --light python -- -B <ticket>/test-stl-prefix-light.py
repo tools exec --light python -- -B <ticket>/test-stl-retained-light.py
repo tools exec --light bun -- <ticket>/test-stl-prefix-oracle.ts
```

Later owning selection after capacity is available:

```sh
repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --manifest-path "🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/📦️mesh-io/📦️packages/🦀️rust/Cargo.toml" -p semio-framework-3d-brep-mesh-io stl
```

## Source-bound native owner

The BRep mesh acceptance owner 75531 is live behind the current Stdio, paid CAD and authenticated Hub priority owners. Its exact scope includes direct STL prefix admission, retained STL geometry, existing STL body import and the new indexed OBJ winding law. The owner has not started Cargo.

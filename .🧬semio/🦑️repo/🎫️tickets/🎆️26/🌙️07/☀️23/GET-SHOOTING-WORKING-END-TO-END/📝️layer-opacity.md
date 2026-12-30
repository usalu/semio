# Per-source-layer face opacity

A Shooting layer mapping can optionally specify an opacity multiplier in the closed interval [0, 1]. Absence inherits the authored material opacity; an empty inspector edit removes the override. The multiplier affects faces and section fills, leaving linework visible. English and German inspectors label it “Face opacity” and “Flächendeckkraft”.

The JSON Schema, GraphQL and protobuf facets, Rust and TypeScript models, mutation path, exact binary64 SQLite rows, render request and browser/native drawing paths carry the multiplier. PNG selects the existing vector fill route for a layer opacity override. Native WGPU export consumes source routes in the IconRenderHost sibling of Scenes, including section look grouping; the earlier Scenes-only search was insufficient to assess parity.

Neutral fixtures cover endpoints, an intermediate multiplier, out-of-range values, null, mutation and reset. The SQLite fixture contains a non-default multiplier and the independent SQLite oracle verifies its binary64 representation. A browser face test checks material multiplication and linework, and a section test checks cut opacity and raster route selection. A native SVG test checks multiplication and request bounds.

Validation: the Shooting SQLite suite passed 53 tests, React section suite passed 12 tests, and React clean-drawing suite passed 45 tests. Targeted typecheck and Rust test route did not return after more than 90 seconds under host pressure; they were stopped and reported as blocker g1-m21-747. The new Rust test and Rust compilation remain unverified. The current renderer cohort and pinned browser stage were not edited.

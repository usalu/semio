# Shooting DWG Dependency Audit

The React activation target depends on its prepare target, which admits boot components and declared browser engines. The Shooting component manifest depends on `semio-hub-shooting`; `🌎️hub/🧩️compositions/🎥️shooting/📦️packages/🦀️rust/Cargo.toml` directly declares `semio-s-artifact-stdio-dwg` under normal dependencies. The Shooting artifact root, schema, editor and config, inferences, and multiple mutation crates also declare DWG as a normal dependency. Removing it from only the hub manifest therefore cannot remove the DWG closure.

The DWG facade `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/📦️packages/🦀️rust/Cargo.toml` depends on `semio-s-artifact-stdio-dwg-snapshot`. Its AC1024 snapshot manifest declares the objects, associativity, blocks, constraints, entities, styles, tables and xrecord crates. This explains the DWG snapshot object owners observed during graph admission.

A text search for `semio_s_artifact_stdio_dwg` and `Dwg` within Shooting sources found no matches. This suggests broad manifest dependencies may be unnecessary, but does not prove macro-generated or indirect use is absent. PNG and SVG are independently declared and must remain available. The artifact root also declares several test crates as normal dependencies; their purpose needs separate audit.

Before narrowing, inspect every affected crate and generated or macro-expanded references, remove only demonstrably unused dependencies, update the appropriate lockfiles, compile the component and run relevant Shooting and PNG/SVG tests, then measure the admitted graph. The existing activation snapshot must finish first; Cargo verification is currently blocked by lease custody. No source was changed in this audit.

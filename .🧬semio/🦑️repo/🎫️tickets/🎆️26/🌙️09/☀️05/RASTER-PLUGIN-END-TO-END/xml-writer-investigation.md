# XML Writer Dependency Investigation

The XML snapshot Cargo manifest declares a path dependency on `🚪️io/📝️text/📸️snapshot/🧵️writer/📦️packages/🦀️rust`, but that package is absent. Its text codec reexports `XmlWriteCursor` and `XmlWriteTurn` from the missing crate. Existing document-cursor, escape, and validation pieces do not supply that writer crate, so redirecting the manifest would be incorrect. This is an incomplete XML package carve.

The repository has a Cargo manifest gate with scoped-closure tests; the failing browser staging step needs tracing to distinguish the requested runtime closure from whole-workspace Cargo resolution before safely changing its scope. No XML implementation or manifest was changed.

## Manifest closure

Read-only tomllib traversal is reproducible with `repo tools exec --light python -- <ticket>/xml-closure.py`. Normal dependency edges from the browser component run through hub raster, SVG, XML and XML snapshot to the missing writer. Native Raster also reaches it through Raster IO, media bridge, PNG, ZIP, XML and XML snapshot. The traversal includes optional and target-specific edges, but the listed browser path uses normal non-optional dependencies. It found one missing manifest for each root.

HEAD retains the full writer in the XML text codec; its attribute wrapping condition was `column + 1 + rendered.len() + closing_width > 120`. The live codec still contains the materializing writer but references a missing external wrapping function and reexports missing cursor types. No historical writer package or tracked cursor implementation was found, so the public cursor contract cannot be reconstructed from available source without inventing behavior. No production files were changed.

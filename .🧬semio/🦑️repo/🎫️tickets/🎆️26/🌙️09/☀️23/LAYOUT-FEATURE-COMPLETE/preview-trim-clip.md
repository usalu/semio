# Preview trim clipping

The native Preview backdrop now publishes `contentClipRect` in page coordinates as `[0, 0, pageWidth, pageHeight]`. The regular JSON value and bounded retained writer use the same backdrop rectangle. Blueprint backdrops and guides omit the field so authoring can use the pasteboard.

The neutral backdrop fixture specifies the expected trim rectangle. The existing native backdrop witness now compares both serialization paths, checks the Preview field against the fixture, and verifies that Blueprint and guide rows omit it. The fixture check returned `[0, 0, 180, 100]`. A conservative maximum-size Preview row used 363 bytes against the existing 1,024-byte writer capacity. The scoped diff check passed. The native witness was added to the release source for compilation under the shared build.

# Canvas2d TypeScript Lanes

Reconciled the Canvas2d portion of the published lane source `3b77405ec912408a3f75f23641f85fe91d17fb68c8373587d511f88f070629ad`: raster source carrier, transient overlay carrier, and folding overlay layers after base layers. The Canvas2d document now declares both optional fields. Restored the published lane contract `b86ff008c9752b77ebe33f4cb1c57000ccc44a834bf0f272bbb5b5046107371c` for the overlay descriptor and complete UTF-8 length-prefixed overlay carrier parser. The peer owns the shared fixture and Rust side.

The shared fixture tests passed in `20261212T171226946Z-23539-6ckdut` (3 tests, 10 assertions). The current renderer `surfaceLaneTexts` accepts only manifest-declared lanes, but overlays are excluded from the manifest, so transient overlay carriers are currently ignored. Renderer changes were deferred while the production capture runs.

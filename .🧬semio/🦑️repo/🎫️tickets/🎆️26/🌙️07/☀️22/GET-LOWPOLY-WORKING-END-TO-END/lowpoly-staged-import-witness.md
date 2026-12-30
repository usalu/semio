# Packaged multi-chunk OBJ witness

The browser acceptance registry contains `io-import-staged-obj`. It submits an actual file through Lowpoly’s Replace scene picker, watches the transient transfer-failed notice, checks the single imported object’s name and all distinct world-space corner coordinates and triangle count against Three.js OBJLoader, and requires a rendered frame. The test compares vertex coverage independently of the triangulation diagonal. It records a screenshot after the frame is available.

The independent fixture run `20261227T152528057Z-91062-llwj68` measured 60,195 raw bytes and 80,260 base64 bytes. It confirmed the file exceeds the ordinary command limit, fits the picker, and comprises one object, 1,426 distinct vertices and 2,700 triangles. The unchanged default output for the separate 100,000-quad journey remains 5,024,369 raw bytes. Runner discovery `20261227T152527409Z-91064-14mcc7` found the new journey. The exact release browser run remains pending.

See [host and staging evidence](large-model-picker-current.md) for the actual host effect test and its measured framing. A transfer that stops before its final page cannot produce a document edit. Targeted early reclamation in the current staged protocol remains unresolved because the staging key has no per-run authority and the shared guest `importAbort` command has independent semantics.

## Paint layers

The browser acceptance registry also contains `png-import-staged`. Its deterministic opaque PNG has a textured lower half and large green and magenta regions. The journey uses the actual layer picker, requires both colors in the resulting composed texture, checks that the imported layer appears by name, and checks that the scene geometry is unchanged. The journey measures the encoded fixture against the ordinary command limit and the picker bound.

An independent Node zlib round trip of the exact 131,072-byte noise plane produced 113,490 compressed bytes (`20261227T152846897Z-19100-75kf38`). The independent host-effect fixture uses a real PNG and checks pixel round trip with pngjs. Discovery confirmed both new journeys (`20261227T153048890Z-35762-ho91ts`). The current release still needs the actual Canvas PNG encoding and browser journey result.

The actual host-effect suite passed again with 29 tests in `20261227T153316878Z-57149-kdrpsg`. The suite uses Vitest; direct Bun test lacks its `vi.hoisted` API.

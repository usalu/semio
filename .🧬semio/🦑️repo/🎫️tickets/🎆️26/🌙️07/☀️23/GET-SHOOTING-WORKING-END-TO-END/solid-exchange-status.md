# Exact solid exchange contract increment

The existing native certified payload is version 1 and contains edges only. It cannot establish solid topology. The topology Body already retains curves, pcurves, surfaces, loops, faces, shells and solids. Added a version 2 neutral analytic-solid schema, specification and unit cube fixture under 🧰️framework/🔨️modules/🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/. Entity labels remain decimal strings to preserve u64 identities.

Verification: repo --language=en tools exec --light node -- '🧰️framework/🔨️modules/🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/test.cjs' passed. The test validates the fixture and negative v1/missing topology cases with Ajv, checks edge and pcurve endpoints, loop closure and opposite edge uses, then compares a computed volume and topology counts with a separate language-neutral schema oracle: 8 vertices, 12 edges, 24 coedges, 6 faces, one shell, one solid, volume 1.

This increment is a contract and oracle only; it does not yet produce or consume the format. A complete importer must enforce every documented semantic condition and reject unsupported or invalid inputs before admitting a solid. NURBS and degenerate edges are deliberately excluded from this contract and must be rejected, never approximated. Curved faces, holes, cavities and invalid semantic cases need independent fixtures and tests during implementation. Wire v1 remains edge-only.

## Topology admission

Added a dependency-free bounded Node reader, topology.cjs, that accepts UTF-8 JSON text up to 262,144 bytes, bounds every pool and total coedges to 4,096, checks shape, finite numeric values, version, references, labels, trim cycle continuity, ownership, reachability, shell connectivity and two opposite uses per edge in each shell. Edge and vertex identities cannot be shared between shells. The success value explicitly has geometryCertified: false. Geometry-to-pcurve agreement, intersections, containment, face orientation and full geometric validity remain necessary before import; this reader must not be used as solid certification.

Verification: repo --language=en tools exec --light node -- '🧰️framework/🔨️modules/🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/topology-test.cjs' passed. It accepts the unit cube and rejects twelve independent schema-valid invalid graphs, including disconnected and shared-edge shells, plus malformed, oversized and version 1 input. Ajv independently checks the fixture shapes. The earlier cube geometry and volume oracle also passed. Producer and native Body importer remain unchanged.

## Native materialization increment

Added the indexed ExchangeTopology materializer in 🧰️framework/🔨️modules/🧊️3d/📐️brep/📸️representation/🕸️topology/📦️solid-exchange/. It constructs native Body arenas while preserving exchange labels, shared curve and surface indices, oriented coedge links, pcurves and ranges. It checks bounds, finite values, labels and topology ownership, reachability, loop closure, shell edge incidence and connectedness. This initial subset accepts only lines and planes and rejects other geometry; it produces an explicit UncertifiedExchangeBody and must not be used as a certified solid. It is not a wire decoder and is not connected to the engine import path.

A Rust test reads the neutral cube fixture using serde_json as a test-only oracle and checks preservation, shared geometry and malformed topology. repo test-file timed out after 300 seconds while capacity was unavailable; capacity status reported negative headroom and nine waiting requests. A separate web-tree-sitter Rust parser accepted both source files without syntax errors. Parsing does not establish type correctness or test success; compile and execute the Rust tests when build capacity is available.

## Native byte decoding

Added decode_json and decode_json_observing to the native materializer, using the existing first-party pack-json parser with duplicate-member rejection. The decoder bounds the input to 262,144 bytes, rejects malformed or extra fields, invalid version and unsupported analytic types, and materializes only plane/line topology into UncertifiedExchangeBody. Its cancellation probe runs between JSON parser work slices and before materialization. A test reads the cube fixture as actual bytes and covers invalid JSON, duplicate keys, unknown fields, unsupported versions and geometry, dangling references, cancellation and size limits. The decoder is not connected to the engine import path and does not geometrically certify solids.

The cube schema and volume oracle passed in Node; tree-sitter accepted syntax in the decoder, materializer and tests. The Rust test remains queued under shared memory pressure and is not typechecked or executed. The coordinator is handling the Cargo.lock update for the promoted first-party pack-json runtime dependency.

The second repo test-file request also timed out after 300 seconds without native test results.

## Native analytic cylinder subset

Extended the native byte decoder and indexed materializer to preserve 3D circle curves, 2D circle pcurves and cylindrical surfaces alongside lines and planes. Other analytic variants remain rejected. The unit-cylinder test loads the neutral bytes, checks both opposite coedge uses of the same periodic seam edge retain distinct pcurves, and checks their surface evaluations coincide. This still returns an uncertified body and is not connected to the engine import path.

Independent check: repo --language=en tools exec --light node -- '🧰️framework/🔨️modules/🧊️3d/📐️brep/📸️representation/🕸️topology/🧬️schema/solid-exchange/cylinder-oracle.cjs' passed, validating the schema and using Three.js to compare 30 points on the edge curves and corresponding pcurves/surfaces; maximum deviation was 2.45e-16. Tree-sitter accepted Rust syntax. Rust compilation/test remains unverified: the earlier requests timed out and current capacity shows negative headroom, 14 active and 13 waiting requests.

## Checked exchange label shift

Added a typed checked label-shift plan used while materializing imported topology and exposed a read-only preflight against a target Body. It checks high-water-mark addition and every source label before returning an offset and next label; errors do not mutate either body. The plan must be recomputed after either body changes. It does not merge or authorize registration.

The neutral label-shift-cases.json fixture covers zero, ordinary, u64 maximum boundary and overflow or invalid source-label cases. label-shift-oracle.cjs passed all six cases against independent JavaScript BigInt and decimal.js arithmetic. Rust syntax parsing passed; native tests remain uncompiled due previous shared-capacity timeouts. Body::merge_selected and its existing callers still contain unchecked arithmetic and are not fixed by this preflight; migrating that API to return a recoverable error requires propagating the result through registry, CAD, STEP and process callers. Never treat a preflight as implicitly performed by those callers.

## Checked import-boundary merge

UncertifiedExchangeBody now owns its topology privately and exposes immutable observation plus merge_into. The method holds the target's exclusive mutable borrow across a full checked label-shift preflight and the subsequent Body::merge call, so overflow is refused before target mutation and the preflight cannot become stale in between. The resulting body is still uncertified and is not registered as a solid. General Body::merge_selected and non-exchange callers remain unchecked.

A native test covers an overflow refusal with an unchanged target and a successful cube merge with preserved shifted labels. The six-case BigInt/decimal.js oracle and tree-sitter syntax check pass; native Rust typechecking and test execution remain unavailable after shared capacity timeouts.

## Recognized primitive reconstruction

Added a strict box recognizer over the decoder-owned sealed Body. It only accepts one origin-anchored box with positive integer dimensions at most 1024, exactly eight corners, twelve axis-aligned line edges with unit parameter ranges, six outward oriented planar four-edge faces with axis frames, no inner loops, exact line/pcurve endpoint agreement and entity tolerances at most 1e-9. The checked topology admission precedes recognition. These bounded integer constraints make the affine endpoint/normal checks exact in binary64, and all other geometry is refused.

BrepSession::import_recognized_box_sync reconstructs recognized geometry through box_prim_sync and its existing constructor provenance; it does not certify topology-only admission. The primitive constructor issues fresh labels; the original imported labels are not preserved. No general B-rep import path is replaced.

Added Rust tests for cube acceptance, hostile altered edge, pcurve, normal, face orientation and vertex, and cylinder rejection, plus a session test for primitive registration and no mutation on refusal. The separate Three.js box-oracle passes for the cube and three hostile geometry mutations; tree-sitter accepts syntax. Rust compile and test have not been verified because shared build capacity previously timed out.

## Native session import boundary

Session::import_solid_json now accepts explicit format semio-brep-box-v2 with raw UTF-8 JSON text. The borrowed input is bounded and decoded as version 2, then the narrow integer-grid box recognizer runs before the existing box primitive constructor and ordinary authority claim publication. Existing OBJ, STL and GLB cases are unchanged. The generic tolerance parameter is not used for this format: the narrow recognition rules check the tolerances in the document. This reconstructs the exact recognized shape and assigns fresh constructor labels; it is not a general B-rep importer.

A session fixture test checks unit cube import and volume, rejection of v1, a hostile edge, a cylinder and 262,145 input bytes, and preservation of the prior handle after refusals. Native tests have not executed. Tree-sitter accepts the modified Rust syntax, and the independent Three.js box oracle still passes.

## Explicit exact-box GLB boundary

Added the semio-brep-box-v2-glb session import format. It bounds encoded input before base64 decoding, bounds GLB to 1 MiB, reuses GlbAttachmentLocator (64 KiB metadata and 256 KiB payload ceiling), and borrows the SEMIO_brep buffer view. Before decoding it requires one default scene, one root node and one mesh, no node transform or children, no animation, skins, cameras, foreign/required extensions, or external/multiple buffers. The exact v2 attachment is the shape authority; the preview mesh is not checked for correspondence. The native decoder must recognize the narrow box before the constructor publishes and claims a handle. Source labels are not preserved. Ordinary GLB import remains mesh-based. The existing native exporter emits edge-only v1 and is refused by this opt-in path; a genuine v2 producer remains outstanding.

Rust fixture tests cover a valid GLB, translation, matrix, children, duplicated roots, node extensions, animation, external buffer, additional scene, v1 payload, truncation and input bounds; a session test exercises claims, placement and legacy refusal. These native tests have not executed. The independent glTF Transform oracle reads a constructed GLB, confirms the exact embedded payload and detects the test node translation; tree-sitter accepts modified Rust syntax.

## Shooting GLB input custody

The Shooting model admission retains uploaded GLB data unchanged, including any SEMIO_brep attachment, but it does not yet invoke the scoped native exact-box import. The existing native GLB exporter emits revision-pinned edge-only v1; emitting v2 needs a separate funded, revision-pinned topology/geometry serializer and cannot be inferred from those edges. No v2 producer or Shooting exact-import wiring was added.

Fixed the concrete inline-data admission hole: import_model now rejects oversized encoded inputs before base64 allocation and verifies decoded size before the GLB early return, while preserving the existing post-conversion bound. The neutral limit.json boundary corpus passed against both Node Buffer and base64-js. Rust tests cover equal and over-limit GLB input and source-byte boundary cases; tree-sitter accepts syntax but native tests were not run because of prior saturated build capacity. Stored references continue through their existing separate custody path.

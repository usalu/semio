# Concrete Forest gallery

The registered id is `hexagonal-cut-concrete-forest-left`, labelled “Hexagonal Cut Concrete Forest Left” in both locales. Its former inline catalogue DSL carries mesh-content and a child handle but no managed mesh-state. The current renderer's `cached_mesh` requires mesh-state. The separate canonical mesh asset has 71 vertices and 57 faces; its UVs differ from those in the old DSL, though topology matches.

The catalogue now defers document creation from the canonical mesh through `concrete_forest_left_owned_document` and the existing DSL printer, as sibling galleries defer their producers. This creates the same managed child identity and state used for default birth. A Rust catalogue ownership regression was added but has not been run. The old DSL is still referenced by separate IO fixture tests and has not been regenerated; this remains a consistency gap.

The bounded source/asset check passed (run 20261227T020155764Z-92341-0le82w, 1 test / 3 assertions); it is structural and does not prove runtime open. A ticket-local browser journey selects House then the forest and checks geometry; managed run 20261227T015929286Z-85854-5xyb3t is still waiting for machine capacity, and the 6097 prototype guest predates the fix. Fresh build, native ownership regression, and browser validation remain required.

## Standalone fixture and queued validation

The tracked Lowpoly references to the standalone DSL are the example leaf’s `PRIMARY_TEXT` and the IO snapshot module’s `LOWPOLY_EXAMPLE_TEXT`; the IO unit test parses the latter, and example asset tests also read the file. The gallery now uses the authored mesh and canonical managed document, but the standalone DSL remains a separate stale representation. Regenerating it requires the project’s actual managed-state serializer and handle encoder; no guessed wire format was written. `repo tools exec --light git -- grep` run `20261227T020740112Z-6702-3mv0gv` established the tracked references within Lowpoly.

Remote-only native example test cell `g77:39` remains pending; managed browser session `8292`, run `20261227T015929286Z-85854-5xyb3t`, has not launched while waiting for memory capacity. Neither validates the change yet.

The remote-only `repo/test_file` request subsequently timed out awaiting the tool after 300 seconds, with no run or worker result. The Rust regression is still uncompiled and unrun. The framework’s `ExampleSource::document_json()` invokes the deferred producer, so the new test exercises the same payload accessor as consumers.

The German gallery label is now `Sechseckig geschnittener Betonwald links`; the English title remains `Hexagonal Cut Concrete Forest Left`. The browser journey recognizes both. The diagnostic browser has never passed admission; at 1,095 seconds it remained 1,341 MB short of the managed memory budget.

## Deferred selection correction

The earlier concern that the producer was discarded was incorrect. Lowpoly play `examples()` supplies this source; editor `catalogue_example_document` rebuilds that list, and `catalogue_example_by_id` calls `source.document()` (which invokes the deferred producer). The reserved action route dispatches the resulting body. The manifest row intentionally has an empty body. The implementation therefore uses deferred source again; the native regression checks that registration behavior and that the produced DSL has the managed mesh. This route remains unverified by execution while native and browser capacity are unavailable.

Browser admission session `8292` was intentionally handed back to the coordinating agent without launching a second browser. It targets the older 6097 prototype, so even if admitted its result cannot validate the new Rust source. The separate authored DSL remains intact until the canonical native serializer can regenerate it.

## Read-only release-path audit, 09:18 UTC

The authored TypeScript and Rust leaves agree on id `hexagonal-cut-concrete-forest-left`, English `Hexagonal Cut Concrete Forest Left`, German `Sechseckig geschnittener Betonwald links`, and icon `file`. The generated source inventory lists that id in the Lowpoly playground row, but the currently committed, stale-channel Lowpoly component descriptor (December 24) has an empty `manifest.examples`; the current deployable plugin/playground projections are also empty. This is a definite present listing gap in those old committed/projected bytes, not proof that the in-progress fresh descriptor will omit it. Readmission must publish and validate the new descriptor and projection before the listing can be established.

The current native artifact declaration and `LowpolyPlayApp::examples` both append the forest's deferred source to the five scene examples. The React picker filters examples to the focused app and locale, supplies a file icon, and dispatches `setActiveExample` with `{ exampleId: "hexagonal-cut-concrete-forest-left" }`. The framework fallback resolves that id against `LowpolyPlayApp::examples`, invokes the deferred producer, parses the resulting DSL and dispatches a full-scope LoadDocument effect. The producer uses the authored mesh through `concrete_forest_left_owned_document`, whose snapshot has a managed mesh-state and matching child handle, then prints it to DSL. This is source tracing; the native open route has not been executed in this audit.

The actual forest assets are the mesh JSON and the separate DSL only; no thumbnail image is authored, and the React picker currently maps every example to the file icon. Therefore an illustrated thumbnail gallery is not present; no claim is made that thumbnails are required by the existing picker contract. The standalone DSL still lacks mesh-state whereas the renderer cache requires it; it remains a real asset-consistency gap for consumers of that separate file, while the picker intentionally uses the deferred managed producer.

The registered browser journey `journeys/concrete-forest.ts` selects House then the exact localized forest label, requires one mesh with over 100 indices and the authored three-axis extents, checks a visible selectable triangle, and takes a screenshot. It does not assert a thumbnail, exact individual geometry, UVs, colors, or the standalone DSL. No `gallery-concrete-forest` result was found among the ticket's 12 current generated journey result files. The focused neutral structural source test passed again (20261227T091858283Z-37532-wykmkb, 1 test / 3 assertions); the Rust managed-document regression and fresh browser journey still require execution against the newly admitted build.

### Browser transfer assertion

The existing gallery journey now verifies every transferred vertex against the original authored position, all authored face IDs, and the face/vertex/UV alignment of every rendered triangle corner. These assertions run after opening the example from the picker and before selection. Independent Three.js polygon triangulation satisfied the fixture with 71 source vertices, 57 authored faces, and 138 triangles. Perturbing one position or a used UV failed as expected (`20261227T092233944Z-49751-3gk946`). Journey registration passed (`20261227T092233944Z-49752-qgijgv`). The built-browser execution still depends on the admitted Lowpoly release guest.

### Standalone export producer

The existing CAD-to-Forest exporter now attaches the managed mesh state and derives its child handle from that state before printing the standalone DSL. Its own assertions parse the printed text and compare both the child and mesh-state payload with the document that produced it. The source change passed the pinned Rust syntax parser (`20261227T093401555Z-94412-ollysk`). The managed exporter and exact standalone asset regeneration remain pending. The app's active deferred gallery source already uses the authored managed factory independently of that standalone file.

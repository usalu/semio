# Native Acoustic room editor

The native surface is `s.acoustic.room@1/*#editor` and declares document schema `acoustic.room` and artifact kind `s.acoustic.room`. Its default snapshot is the validated Acoustic default scene at revision zero. The `setTemperature` action accepts `{"temperature":30}` in degrees Celsius, requires `artifacts.write`, and emits the existing revision-checked room mutation using the current snapshot revision. The allowed range is −20 to 50 °C.

The editor declares English and German labels, a native text room view, bounded command admission, owned mutation batch admission, cold replay owners, and paid child projection. Its registration uses the shared room codec and the framework original native registration. The journal and codec retain the authority for validation and mutation replay.

Source syntax was checked by Rust AST parsing. Trait expansion, compilation, genesis admission, action publication and remote catch-up require the component build and real Hub acceptance probe; no successful end-to-end execution is claimed here. The conservative fixed genesis admission budget also requires checking against actual funded runtime admission.

The typed `setDimensions` action takes width, depth and height in metres (0.5–100); shrinking past a source or receiver is rejected by journal scene validation. `setAbsorption` takes a boundary name and six coefficients `hz125` through `hz4000`, each in [0, 1]. Both use the same active revision and owned publication as temperature. The source includes checks against the shared journal fixture and invalid input, pending component compilation and execution.

The shared journal fixture and events pass the existing independent JSON Schema test (1/1). The editor source passes Rust AST parsing. Native editor test execution remains pending the component build.

The editor also exposes `moveSource` and `moveReceiver` with stable `id` and `x`, `y`, `z` coordinates in metres, and `setSourcePower` with stable `id` and relative `power` in [0.01, 100]. These use the same bounded publication and active revision as other edits. The room journal checks membership, position within the room, and source/listener separation. The shared fixture schema test passed and Rust syntax parsing passed; native editor tests and runtime admission still require the component build. Listener orientation is now stored in the shared scene and exposed by the revision-checked `setReceiverHeading` action.

The native room preview is registered as a standard world-3D window. It renders twelve bounded room edges and source/listener markers using the scene snapshot, with a separate room details window. A dependency-free Rust harness matched the preview edge centres and extents to Three.js geometry for the shared room fixture and a second noncubic room. Rust AST parsing passed for the component source. Native viewport rendering and publication remain pending a built component. [Geometry oracle](native-bounds-oracle.mjs)

The native `setReceiverHeading` action writes per-listener heading via the same revisioned artifact journal. The native wire provides `receiverHeading` in simulation pairs. The viewport rotates the listener cone from positive y toward positive x when the heading increases. The standalone Rust checks and the shared journal replay passed. Runtime admission remains pending.

The editor also exposes `addSource` (`id`, `x`, `y`, `z`, `power`), `removeSource` (`id`), `addReceiver` (`id`, `x`, `y`, `z`, `heading`), and `removeReceiver` (`id`). Scene validation enforces unique IDs, room bounds, source/listener separation and at least one of each. The editor AST and shared journal fixture schema checks passed. Native editor and Hub acceptance tests require the component build.

## First-order viewport paths

The native room viewport draws the direct path and the audible first-order wall reflections for the first source and listener. Direct and reflected segments use different widths and colors, with localized wall labels. Fully absorbing walls contribute no line. The viewport and hybrid Rust simulation use the same wall intersection and image-source calculations; preview rendering visits six planes and renders up to 13 path segments for one pair. This avoids computing decay or the other source–listener pairs for the viewport.

The 21-test engine suite passed, including analytic floor location, distance and wall endpoint exclusion (`20261230T070408377Z-87258-qla5jz`). The standalone segment test plus four independent Three.js projection cases passed (`20261230T070603971Z-95590-sk8r2u`). The native viewport source parsed and has an authored component test for six reflections and exclusion of a completely absorbing floor. The compiled viewport has yet to be mounted for rendering or interaction verification. [Projection oracle](native-preview-oracle.mjs)

### Preview publication bounds

The native bridge caps dynamic instance IDs at 256 bytes. Acoustic allows 128 Unicode characters, which can occupy 512 UTF-8 bytes before adding the role prefix. The preview now uses short role-and-ordinal IDs and keeps the original names in the labels. It hands its newly built scene to the framework's owned publisher, so delivering scene lanes does not copy the JSON strings. A component test exercises a full valid 41-instance scene with maximum-length Unicode identifiers. The endpoint test now counts markers independently of room edges and paths. These component tests are authored and syntax-checked, with linked execution still pending.

# BIM Section API Audit

The wwzHpOc build's rendered compiler message in run 20261209T030628501Z-57820-iwcvgl reports E0308 at Section line 110: the scene helper expects the UI contract SurfaceKind while the imported plugin SurfaceKind is the separate UI declaration kind. The current source uses semio_plugin::app::SurfaceKind::Canvas2d for the helper and retains the declaration kind for WindowKindDefinition, matching the diagnostic and helper declaration.

Static inspection found no further concrete mismatch in the touched Section or Play App calls. Canvas2dScene and Canvas2dFraming fields match current declarations; the optional WindowResourceRequests, scene selection and render parameters match the consumer signatures. The Section regression is mounted in dispatch-context's mirror, whose Cargo manifest declares its direct semio-ui-contract, semio-framework, pack-json and serde_json dependencies. WindowResourceReader accepts the Copy resource, provides one-based next and accepts WindowResourcePage plus &str, has a Debug refusal for unwrap, and complete returns Option<&str>; these agree with the test. The resource producer uses the same semantic lane key, segment-zero owner, request offset and rows used in that test.

This is source-level checking, not compilation or runtime validation; no other edits or builds were made.

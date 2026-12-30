# Camera diff TypeScript and JSON schema

The authored diff schema now defines a sparse `CurationCameraSlot`: `camera: {}` removes the image camera and `camera: { camera: Camera }` sets it. The TypeScript diff parser uses the canonical camera parser and rejects unknown slot fields and malformed cameras. The TypeScript mutation union and authored aggregate mutation schema now include `changeImageCamera`.

The neutral camera fixture drives the existing mutation leaf against the committed pre-state and checks add/remove sparse output, parser round trips, malformed refusal, and independent Ajv validation of the authored diff and mutation schemas. The focused camera test passed 1/1 (14 assertions); the related preview replay test also passed. Ajv reports existing unrecognized numeric format annotations, while the structural checks run.

Native source review: the operations mirror mounts the camera leaf, diff and inverse; the aggregate exposes the mutation and builder; both text and binary mutation paths reference it. No Rust build was run. The native owner added the explicit `skip_serializing_if` attribute to `CurationCameraSlot.camera`; native compilation and wire execution remain unverified.

## GraphQL and Proto facets

The authored diff GraphQL and Proto facets now use a nested camera slot so an absent slot means unchanged, a present empty slot means removal, and a slot containing a camera means assignment. Their mutation aggregates also reference the existing camera payload; the Proto aggregate field is 14, distinct from the native binary codec tag 13. The existing binary TypeScript facet exports only a byte-array type; the Sourcing source search found no TypeScript binary tag table to update.

The expanded focused test passed 2/2 (23 assertions): GraphQL parses both facets; protobufjs parses the actual schema definitions and round-trips the three presence states; the original JS/Ajv cases remain green. This is a light source-level and independent codec proof, not a native compiler or browser test.

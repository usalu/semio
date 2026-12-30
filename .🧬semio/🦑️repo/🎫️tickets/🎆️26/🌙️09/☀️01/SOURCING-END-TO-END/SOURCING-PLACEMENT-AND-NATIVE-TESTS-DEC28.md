# Sourcing model placement and native test ownership, December 28

The mounted Sourcing editor exposes position, rotation and uniform scale for the active attached representation in Details. The reset clears its authored placement and keeps the model and representation identity. The direct application reads the addressed stock row by reference. The leaf validates position, quaternion and positive scale and emits a sparse placement slot. Position, rotation and scale edits therefore keep mesh coordinates and media payloads out of forward and inverse mutation history. The render still draws the same representation with its projected placement.

Placement is mutation opcode 14 in the native binary codec. Its text, JSON, GraphQL, Proto and TypeScript facets share the sparse assignment and reset semantics. The independent language-neutral vector records the placement of a stock mesh. The TypeScript implementation passed its schema and fixture checks with Ajv, GraphQL and protobufjs, including a trap that would fail on a mesh-source read. Native assignment, inverse, canonical JSON and text/binary round-trip tests are wired into the domain-laws integration target and await the native build.

The repository limits check found that the original Operations unit-test target exceeded 262,144 source bytes. It now reaches 250,847 bytes after moving the existing domain laws to a dedicated integration target. The app viewer and artifact-panel suites also have a dedicated integration target. Existing suites still run through the same packages. A second limits check found Operations above the active-line and source-file limits and the app test owner above the source-file limit. Those additional findings are still under repair. Both new Rust test roots and the placement sources passed syntax parsing.

Selected photos with no camera now enter the image preview directly from the stored row, before reconstructing or allocating geometry. A batch of calibrated photo planes computes one object centre and no longer builds and throws away camera JSON for each plane.

The native release build is below its admission threshold. No new bundled receipt or staging occurred.

## 09:38 UTC follow-up

Source ownership now comes from the existing mutation and command crates. The canonical physical source counts are below the operations and app caps. See [the ownership and enforcement report](SOURCING-SOURCE-CLOSURE-DEC28.md). The independently verified GLB fixture and the real desktop smoke flow now require painted scene evidence, exact position/rotation/scale, persisted reopen and reset in each locale. Six supporting Node checks passed. The managed package and browser run remain pending.

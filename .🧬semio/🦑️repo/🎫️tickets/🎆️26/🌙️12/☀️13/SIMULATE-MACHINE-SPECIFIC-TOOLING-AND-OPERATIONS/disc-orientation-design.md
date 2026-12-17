# Disc Orientation Contract

DiscCut currently encodes only diameter and kerf, so the inference cannot distinguish an axial surfacing pad from an edge-on saw without guessing from parameter or machine identifiers. The authored angles are radians (the miter parameter maximum is 1.0472).

A complete contract should encode an axial or edge-on orientation and, for an edge-on disc, an optional typed bevel or miter angle referring to a named capability parameter. Axial uses the cylinder's unrotated Z axis. For an edge-on disc, the zero-angle cylinder axis is X. A bevel changes the axis to [cos(a), 0, -sin(a)]; a miter changes it to [cos(a), sin(a), 0]. Compose rotations in the order Rz(miter) Ry(pi/2 + bevel); a pose using axis-angle must derive its axis and angle from the resulting quaternion. No identifiers should decide the geometry.

The schema and each catalog, format projection and descriptor must change together. In particular the SQLite table, row width, encode/decode and semantic accounting must agree; the host envelope must account for additional serialized fields. The JSON, TypeScript, GraphQL and protobuf contracts, mutation schemas, binary/text/SQLite fixtures and catalog component descriptors also need regeneration and parity checks. The circular and table saw use bevel; wood miter and metal cold saw use miter; concrete surface grinder is axial; other catalog discs are edge-on without angular mapping.

The implementation uses a tagged `DiscOrientation` with axial, edge-on, bevel and miter variants; the angular variants require a parameter name. Catalogs and assets declare their orientation. Rust and TypeScript SQLite projections, JSON, GraphQL, protobuf and TypeScript schemas, component JSON and packed descriptor payloads were updated. The shared `disc-orientation.json` cases exercise axial, edge-on and tilted axes; the Rust test uses Rodrigues rotation and `disc-orientation-oracle.mjs` independently compares all four cases with Three.js. The Three.js oracle passed. Native schema, catalog and persistence tests remain pending.

AJV independently accepted all four valid orientation cases, rejected missing angles and invalid variants, and accepted every recipe in the four descriptor catalogs. Each catalog’s manifest and contribution JSON payloads match byte for byte, and that exact payload occurs in its packed descriptor. These checks do not replace native Pack decoding or compiled catalog parity tests.

The authored timber and concrete forest assets use bare nested orientation statements (`bevel angle=tiltAngle`, `edge-on`, and `axial`), as required by the DSL parser and emitted by the DSL printer. A direct native parse run is pending.

The static `disc-asset-syntax-oracle.mjs` passed for all five authored disc statements. The native text tests now assert decoded bevel, axial, and edge-on variants as well as DSL round trips; the ongoing native test still must finish to verify parsing and replay.

Native `timber_document_replays_every_step_with_monotone_subtractive_volume` passed after the syntax correction; it directly parses the authored demo, compares its scene to the neutral fixture and replays all steps. Concrete forest direct parse and round-trip remain pending.

The full retained native inference suite passed all 16 tests, including loading the concrete forest and its axial/edge-on disc variants and the exact timber replay. The model text and SQLite test targets are running separately.

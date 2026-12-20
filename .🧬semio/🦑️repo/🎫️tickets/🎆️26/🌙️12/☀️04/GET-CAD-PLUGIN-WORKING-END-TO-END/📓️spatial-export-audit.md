# CAD Spatial Export Audit

The spatial export function in the CAD editor kit currently emits empty objects for all modes. The selected command had passed an empty interaction snapshot; it now forwards the live dispatch interaction.

The existing spatial importer reads flat topology and object IDs, typology, and primitive references; it resets placement, visibility, locking and naming. The composed geometry also owns B-rep child snapshots which its transient CadGeometry serialization deliberately skips. A correct round trip requires a wire schema for those snapshots, admission and child reconstruction, and faithful authored object fields. Serializing transient CadObject directly is insufficient. The solid modelspace and pane exports call the actual composed world solids and are not stubs. The spatial effect currently serializes JSON while naming the file spatial.dsl.

The patchObject manifest no longer advertises unsupported material and dimensions. No local heavy build was run due to fleet capacity.

The export guard now refuses nonempty addressed models with typed code cad.export.spatial-unsupported; selection-only checks apply to live selection. Unit coverage exercises selected, current and modelspace modes against the composed forest fixture. The guard deliberately does not claim support for primitive export.

The existing importer computes a content-addressed child ID from model content without retaining that content; cad_genesis_model then constructs an empty snapshot for a non-bundled child. A LoadDocument of a spatial payload therefore needs native custody for the imported child packs to preserve objects.

# Polygonal type preview test and oracle

The ticket fixture exports text from ifc-polygonal-type-fixture.ts: unchanged official polygonal-face-tessellation.ifc Body #28 / face set #27 is also referenced by authored type #4003 and map #4002 with shifted origin (1000,2000,3000) source units. Original product #30 remains intact. Baseline 20261229T114801415Z-38058-0x3uz8 returned zero preview meshes, with cancellation passing. Overlay 20261229T114920335Z-43760-x8bvmx passed four tests and 17 assertions: local ±10m bounds, origin metadata, 6500 m³ volume including the void, snapshot immutability, cancellation, exhausted grant and Ajv validation of neutral vectors.

WebIFC 0.0.81 separately rendered occurrence #30 using the same Body, reporting 28 triangles, ±10m bounds and 6500.000000000001 m³ (20261229T114936820Z-45367-5vdcft). This compares aggregate geometry, not independently rendered type-map semantics or triangle topology. No browser run was performed.

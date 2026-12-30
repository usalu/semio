# IFC slab and column prism authoring

The existing sparse wall builder accepts a closed optional `kind` of `wall`, `slab` or `column`; omission preserves the existing wall output. Length is the local X profile extent, thickness the local Y extent, and height the extrusion along local positive Z. The XY placement locates the profile centre at the storey elevation. All dimensions use the unique metre project unit required by the existing storey admission checks.

The neutral prism vectors and command schema are tested together with the existing wall suite. Receipt `20261228T013230514Z-61874-751c5u` passed seven tests and 50 assertions, including schema rejection, centered placement, IFC class and predefined type, dimensions, EXPRESS population validation, geometry extraction, STEP roundtrip and reversible initial and insertion transactions. The coordinating worker is validating browser-authored exports with WebIFC independently.

The verified `wall.ts` SHA-256 is `03d37b71cd43226fa3ec047ed3605a9a5de6bd355904aeb3fba88da6cb185243`.

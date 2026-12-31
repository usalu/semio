# glTF snapshot omission provenance

The typed snapshot now owns `omitted_opaque_glb_chunks`, as already expected by SQLite backing, editor warnings and the explicit GLB omission confirmation. The direct GLB decoder, package importer, retained direct/archive import and IFC native receiver propagate the validated unknown-chunk count. JSON input and newly authored fixtures set the field to false. The pack snapshot record, native projection and SQLite snapshot retain the field.

The neutral snapshot schema requires the field; 349 snapshot values in 335 JSON fixture files were updated and validated with Python. An isolated rustc test of the actual GLB scanner passed for an unknown chunk, and 37 provenance-bearing Rust files parsed. Two native regressions were added for direct import and SQLite round trip. A targeted model test is queued behind the active native build; the end-to-end import/export tests and native type checking have not yet passed.

The broader renderer registry suite passes 56 tests. The TypeScript snapshot readers preserve the required boolean; their neutral fixture passes one test with four assertions and both files pass targeted TypeScript type checking. Five cross-package Rust files also parse successfully. The repository native test request timed out after 300 seconds without a result. The source and fixture inventories are [gltf-provenance-files.md](gltf-provenance-files.md) and [gltf-provenance-fixtures.md](gltf-provenance-fixtures.md).

## Native follow-up

The snapshot root `Default` initializer now explicitly sets the omission flag to false, addressing the reported E0063. A targeted offline model test in the glTF workspace was attempted in the shared native lane. The first run stopped while rebuilding dependencies, and a resumed run ended with exit 143 before glTF diagnostics or test execution. The lane was released and the other native workers were notified. Native type and integration verification remain outstanding.

# IFC4 shared paged entity contract

The private model contract owns the IFC instance id and distinguishes simple rows from complex rows. Each partial entity owns a class name and paged ordered values. Existing paid pages can move into this representation without flattening.

Model contract manifest: 99de18622d9c07fd7b8a01d12a94fdad46f9829773ae3fdbde8a69ba6a9c4bf4. Optional model fixture successor: 1dab097e3632541fbbe28d98be5dd934c37d8477de722f643eb6cb6e10d8022c. SQLite simple-row adoption: e3873bfb9ab6622af685af0cfddc8f9812ba65c76bd7ef9469460567f755adaf.

Rustfmt passes, but no Rust compilation was run. The independent verify-ifc4-paged-entity-contract.py oracle checks a real IfcOpenShell simple IFC row and SQLite simple/complex ordered shape with 908 values; it does not validate IFC complex semantics. The model snapshot, its consumers, complex row issuance, indexed receiver and registered decoder still require migration.

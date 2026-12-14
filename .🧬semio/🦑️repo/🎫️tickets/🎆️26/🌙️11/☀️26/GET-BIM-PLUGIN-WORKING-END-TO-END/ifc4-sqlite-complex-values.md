# IFC4 SQLite complex argument values

The shared value source now has a complex variant bound to the entity, claimed component and component argument cursor. Existing scalar, string and aggregate source owners can consume its value identity. Private component publication and page owners preserve the existing output-before-ack protocol and paid page reservation.

Value source manifest: 3a51328e8066450ba10b9d3a482197f5c6a1285263da790a73493ed561a43270. Publication and pages manifest: ec45b6783185d3c8ef7ac3da11b54e40e83ce6e7b3933d2a6f1d89baca4177f2. They depend on the previously staged complex cursor and class manifests.

The independent verify-ifc4-sqlite-complex-order.py SQLite oracle passes ordered component ownership and scalar/string/unset value ordering. Rustfmt passed, but no Rust compilation or denial/replay fixture was run. Reference values, component issuance and full decoder registration remain open.

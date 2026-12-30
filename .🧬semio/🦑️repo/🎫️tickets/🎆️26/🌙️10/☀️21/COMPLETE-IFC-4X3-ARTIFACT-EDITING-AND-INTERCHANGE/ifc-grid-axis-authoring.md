# Native IFC4.3 grid axis authoring

The original grid-placement fixture contains `IfcGrid #283`, `IfcGridAxis #115`, and `IfcPolyline #111`. Five `IfcVirtualGridIntersection` records refer to the axis. Editing its `AxisTag` preserves their geometry and references. The grid placement also has many dependent `IfcGridPlacement` records and stays outside this tag edit. The neutral fixture specifies the exact original and changed records and dependent identities. The editor will scope changes to a selected grid's exclusively owned axis and the catalog-declared tag field. Scene readback and history are separate gates.

Read-only source graph observation `20261229T230734017Z-67963-cegzet`. Initial browser reproduction on R269 `20261229T231027322Z-74799-cyzhyf`.

The ticket-only native tag proof passed 2 tests and 11 assertions for original-grid history, exact export/undo/redo, and shared-axis refusal (`20261229T231341263Z-81485-68gaxq`).

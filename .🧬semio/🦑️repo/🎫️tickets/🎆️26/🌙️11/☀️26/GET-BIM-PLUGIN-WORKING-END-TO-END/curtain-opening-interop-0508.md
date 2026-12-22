# Authored curtain opening IFC interoperability

The neutral fixture defines a void, window and door on the authored curtain. The IFC export writes the curtain before its opening relations; import reads those relations after restoring authored curtain identities. Existing generated panel fillers retain their own identities. Both IFC dialects have authored Rust relation assertions and a round-trip test is present.

IfcOpenShell independently confirmed both schema types accept the relation (run 20261221T050309291Z-2627-ose8se). The ticket oracle checks the actual curtain host, unique void, matching fill class and tag, and distinct fill/void root identities. Actual exported IFC bytes and the Rust tests still require a managed compiler run; this is not yet a green end-to-end witness.

The neutral oracle itself passed both IFC2X3 and IFC4 synthetic positives plus a wrong-host negative using IfcOpenShell in run 20261221T050915905Z-17530-xvibhi. This validates the independent checker, not exported file geometry. Missing curtain hosts and missing inferred curtain layouts now produce explicit opening diagnostics. The generated opening retains the authored tag for import while the filled product retains the semantic GlobalId.

Set `SEMIO_TEST_ARTIFACT_DIR` to the ticket generated directory while running the focused exporter test to emit `curtain-openings-ifc2x3.ifc` and `curtain-openings-ifc4.ifc`. Run `curtain-opening-ifc-oracle.py <ifc> <curtain-openings.json>` for each output with the workspace IfcOpenShell environment. The importer round-trip now covers both dialects and checks curtain authored data and opening host, type, offsets, flips and sill.

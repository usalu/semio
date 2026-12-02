# VDI 3805 Remaining Scene And Demo Checks

The historical q7 failures used older fixture assumptions. The radiator fixture contains another product, so its extent-grip assertion now counts the radiator's handles. The pump fixture references geometry, for which the projection intentionally supplies geometry handles instead of attribute handles; the attribute-grip test clears the reference to exercise the documented geometry-free case. The radiator heat-output and valve flow diagram axes now use Power and VentilationRate, matching their units.

The mutation demo test base now contains the edition override targeted by its removal case, while the manufacturer case changes the header instead of replacing it with itself.

Sheet 8's record definition is explicitly unverified in the current evaluator. Two older compliance assertions now pin the unverified status and absence of an invented remedy. The independent mandatory/domain comparison is only applicable where record definitions are verified. The sparse diff GraphQL schema references catalogue rows and does not redeclare the snapshot's accessory and component fields, so the snapshot field parity assertion applies to the snapshot and root schemas.

The ISO 16757 q3 taxonomy and diff emptiness failures are stale against current source: five windows are asserted and selection class, selection series, constraints and part-number inputs participate in diff emptiness.

Verification: `repo test-file` for the VDI scene failed before test execution on g1-m01 because the resource lease database was a symbolic link (reference ca7f9ac3). A local `repo cargo` run and separate mutation and compliance/oracle `repo test-file` runs were started; see their final outcomes in the coordinating agent's report.

The nested product-removal test now independently removes the matching derived index entry from its expected JSON. Deleting a product deliberately updates this index; keeping the entry in the expectation contradicted the index ownership law.

The curve marker defect was a production resolver bug: `points[0].y` has first segment `points[0]`, not `points`. Indexed points now map to `ChangeCurvePoints`, and a regression exercises resolution, application and undo.

The separate mutation text `repo test-file` run also failed before executing tests because g1-m13 had the same symbolic-link lease-database problem (reference 5dc8e0c6). Other targeted runs remain in progress.

The nested editor targeted run also failed before executing tests on g1-m01 with the same lease-database error (ca7f9ac3). Local Cargo is queued behind the memory capacity guard. Remaining targeted compliance/oracle and curve mutation runs were still active at handoff; no passing verification is claimed.

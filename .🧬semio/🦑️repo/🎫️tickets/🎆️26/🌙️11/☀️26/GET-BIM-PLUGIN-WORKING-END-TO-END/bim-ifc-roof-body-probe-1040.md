# IFC roof mounted candidate proof

The candidate-bound `ifcRoofBodyProofV1` runs the real IFC import and native export in separate English and German browser sessions. It checks exactly one flat roof, the four independently measured footprint vertices, a positive layer stack totaling 0.2, storey height 3, and base offset 0. After validation it emits canonical base 3; the old offset 3 is rejected. It does not claim verification of painted pixels.

The fixture bytes have SHA-256 `bbf5a17b9971fc9e193017221ec9567115c1667b2e3b3700e8370dd0bb0d596a`. The independent IfcOpenShell geometry oracle reports world bounds x=[0,2], y=[0,1], z=[3,3.2], as recorded in the accompanying roof patch audit.

The scoped proof captures its browser, mounted driver, model oracle, fixture module and shared native export helper. Dependency closure and missing-file rejection were checked before browser capture. The focused run `20270101T104026132Z-15249-4sg46c` passed 3 tests and 13 assertions, including negative elevation, footprint, thickness and missing-roof cases. No mounted candidate browser run has been performed; that remains contingent on an available sealed candidate.

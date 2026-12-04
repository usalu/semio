# Authored Generation3D Example Acceptance

The React journey previously iterated only the picker options it could see, so one working option could satisfy the example row even if other authored examples were absent. The WGPU matrix used a hard-coded list that happened to agree with the current nine examples.

Both probes now read the checked-in procedural component descriptor's examples for `s.procedural.generation3d@1/*`. React rejects missing, extra and duplicate options before grading geometry, joins each displayed label to its native geometry oracle by authored ID, and places the initially selected document last so the first action tests an actual example change. WGPU derives its default matrix IDs from the same descriptor and continues to use the published geometry oracle independently for each role.

The descriptor and committed native geometry fixtures contain the same nine unique IDs. A neutral five-case fixture covering exact, missing, duplicate, unexpected and empty rosters agreed with an independent SQLite relational check. The focused roster test passed with 13 assertions and both browser scripts parsed. These changes strengthen the acceptance conditions and have not yet been exercised in a mounted run.

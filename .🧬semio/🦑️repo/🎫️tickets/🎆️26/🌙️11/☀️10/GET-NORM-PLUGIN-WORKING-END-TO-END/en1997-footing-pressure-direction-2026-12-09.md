# EN 1997 footing pressure direction (2026-12-09)

The footing section previously took the absolute moment for eccentricity and always put maximum contact pressure at the right edge. A negative moment therefore displayed the wrong side of the foundation as most heavily loaded. The pressure diagram and its table now use the sign of the governing moment, while retaining the magnitude for pressure and load-case selection.

A regression exercises both signs for eccentricities inside and outside the kern and checks the mirrored accessible table. The focused remote-only `repo test-file` request did not return a result and was cancelled; local compilation was held while the coordinator allocated the local build slot. No test pass is claimed.

For a resultant at or outside the base edge, the former machine-epsilon clamp produced an invented, enormous pressure. The contact calculation now returns no compressive equilibrium solution and the accessible alternative says so. A boundary regression covers this case.

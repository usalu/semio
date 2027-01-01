# Convex planar AdvancedBrep preview candidate

R380 extends both IFC4.3 preview routes beyond the rectangular shell. It verifies authored planar faces with straight native EdgeCurves, including oblique faces. It reads exact STEP coordinates, checks the plane associations, loop orientations and opposing shell edge uses, then proves every remaining vertex lies strictly inside each outward face plane. Refused geometry keeps the existing diagnostic. The native source remains the input to export.

The synthetic oblique tetrahedron passes both the actual mapped occurrence path and the type-map path in declared IFC units. Open shells, incorrect face sense and curved controls are refused. WebIFC 0.0.81 independently recovered the four native faces and the same four vertices, four triangles and positive signed volume. The combined geometry and preview suites passed 5 tests and 34 assertions in 20270101T060052198Z-64939-j0vswq.

The 12-file source delta passed strict TypeScript in 20270101T055853370Z-60472-27x9hx. Source plan 2abfe5e4a07a357f7f876ce1b4c1d811c76cffe9ed16e38d24832e3adc18ecaf. Two ordinary builds produced identical authentic assets totaling 7,067,947 bytes. Manifest 18c1de5171d9ef0b846eac154f79088b2a4c1b30aee2fa62774298bf379aeef6 (receipt 20270101T055910745Z-61103-mmqvpo).

Chromium passed the physical type and placed projections and exact native exports in 20270101T055959970Z-62880-e9n6cl (one case, six assertions). The IfcOpenShell setup first timed out, then failed to import its native wrapper. The pinned cached wheel's native wrapper was linked into the ticket test environment after its RECORD checksum matched. The managed retry is 20270101T062238437Z-13158-mvx463. The installed Pages release remains R373.

IfcOpenShell 0.8.4 completed the retry for the exact oblique AdvancedBrep, with zero IFC4X3_ADD2 EXPRESS violations, four vertices, four faces and source-unit volume within 4e-15 of 32. The result is recorded in 20270101T062238437Z-13158-mvx463.

# Native IFC solid rotation with optional directions

The R403 source fixed placement copying. A rotation on a private placement already present in the input still had no exact source when its two optional direction fields were unset. The native pre-fix test refused that candidate in `20270101T093310424Z-73589-hdi8tm`.

R404 accepts those two optional IfcAxis2Placement3D fields when the candidate points to newly appended IfcDirection records. A required placement field still needs an original reference. The exact candidate source matches the edited graph before adding certified triangles. The untouched geometry and all unrelated source bytes retain their original representation. A native test verifies the new reference identities, the 16 certified positions, and exact Undo and Redo. Combined native four cases and 30 assertions passed in `20270101T093352117Z-80160-qa4jck`. Strict TypeScript passed in `20270101T093352116Z-80159-xisecn`.

Two ordinary builds authenticated 10 assets totaling 7,077,576 bytes. Plan `cf8abf236a37454cfaaf286b33c3181ad69b208e2d26e82b4b43ae88a319cf57`. Package `c7ace1709b74e4cda13280e17e20838fd7092855fe64d547a8b4331e22e3b35c`. Authentication `20270101T093423180Z-85920-pfudzi`. The browser acceptance journey checks the actual view, native direction references and exact Undo and Redo.

IfcOpenShell independently validated the expected original and rotated models with zero EXPRESS violations, 16 vertices, 32 triangles and unchanged 72 m³ volume. The 45-degree world rotation matches all 16 vertices with the original placement origin retained. Receipt `20270101T094722148Z-83397-vza79g`. The rotation source is included in the R405 candidate.

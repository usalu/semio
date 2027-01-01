# Native planar IFC shells with authored inner bounds

The neutral IFC4.3 fixture uses explicit inner bounds on the two caps of an AdvancedBrep tube. R391 refused the valid fixture at the single-bound admission rule in `20270101T080905144Z-77999-gi9o2c`. R393 preserves the actual oriented edge loops and their source plane, couples the outer and inner boundaries with the existing bounded ring triangulator, checks exact coverage and orientation, and validates closed connected topology. The fixture retains 16 source vertices, 32 triangles, volume 72 and the through-hole.

Native cases verify a correct tube, rejection of the wrong inner winding, and rejection of an inner loop outside the outer face. The focused run passed ten cases and 25 assertions including the retained concave and reentrant shell checks. Strict TypeScript passed the one-file application overlay. Receipts `20270101T081230700Z-41582-xdfi63` and `20270101T081230697Z-41581-esk9wv`.

IfcOpenShell 0.8.4 independently reported zero IFC4X3_ADD2 EXPRESS violations, 16 vertices, 32 triangles, the same source points and source volume 72. Receipt `20270101T081243768Z-45150-w3a962`. Source plan `ee8d740c40215806b6b77d29abccbc0f5b6c4a607012308eaa8770247fbea834`. Matching standalone builds are under receipt `20270101T081322910Z-58530-dpd76e`.

[R392 local release](ifc-r392-concave-face.md)

The managed independent geometry and EXPRESS check passed. The two standalone builds emitted identical packages with ten assets and 7,074,015 bytes. Manifest `b0373555719b5e6205411ebe51dc2f0aa830e100ce003af72c1b1559f9d11009`, source plan `ee8d740c40215806b6b77d29abccbc0f5b6c4a607012308eaa8770247fbea834`.

Exact qualification passed 26 cases and 94 assertions in native, Chromium and WebKit. Each browser painted all four quarter points and left the center transparent in the Model and Type previews. Both previews downloaded the original STEP bytes. Qualification `20270101T082040585Z-87009-2wafc0` binds registry `6a994647ae6416ee8652068a8d300d457d3ca857794c923d3f59c821d4e16a9f`.

Ordinary installed source reproduced the exact package before staging. The installed checkout passed independent asset verification `20270101T083143072Z-73920-39aa3z`. Source journal `226f8d657741bcdc22a5f370052f37aa545fe7f5a99494e93eddff5970f55c77` and Pages journal `2ba75e74026d5fe8c30d49a8e6b88485d74ed3992394cd5356f32ef26ae86d43`. Physical Chromium smoke passed two cases and 12 assertions for the installed checkout under managed publication `20270101T082757775Z-56143-0rak9y`.

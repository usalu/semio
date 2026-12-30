# Section width precision

The hatch density uses sectionPieces to infer a width from contour area and perimeter. Absolute-coordinate shoelace products cancel for translated sections; subtracting the quadratic roots cancels for thin sections. The section calculation now uses coordinates local to each ring and the rationalized quadratic root. Shared JSON vectors cover a translated rectangle and a thin strip; the existing polygon-clipping oracle is evaluated in translated coordinates and uses the stable root.

Verification: `repo --language=en tools exec --light bun -- test` ran the section-cut suite: 55 passed, 0 failed, including polygon-clipping, manifold and three.js checks. The repo test-file route remained pending without output and was cancelled (blocker g1-m21-743).

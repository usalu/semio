# Box preview dimensions in the React viewport

The React renderer in cut `cd9e33d84e54` enlarged every Box preview axis below 50 mm. The authored CAD interaction permits positive dimensions below 50 mm and passes its exact corners and height to both the viewport preview and the solid commit. A 20 × 30 × 10 mm Box therefore appeared as a 50 mm cube before commit. For a rotated Box below its construction plane, the enlarged height also put the top of the preview on the wrong side of the plane.

The live React renderer now scales its shared unit box and edge geometry by the exact authored dimensions. An axis still gets a 50 mm placeholder during an incomplete gesture when its extent is zero or its height is absent. Placement and rotation retain the authored construction rules. The already-held source cut was left intact.

The existing neutral renderer fixture now covers a compact Box drawn backwards, a compact quarter-turn below grade and a coincident footprint during the first click. The independent Three.js world-coordinate checks reproduced both compact sizing failures before the fix under `20270101T122030057Z-32165-g55t7h`. All nine cases passed afterward under `20270101T122057537Z-32644-vgsct1`. Exact packed-site rendering is pending.

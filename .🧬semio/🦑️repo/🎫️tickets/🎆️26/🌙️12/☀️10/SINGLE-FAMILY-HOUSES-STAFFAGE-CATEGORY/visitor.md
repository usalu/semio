# Visitor model and checks

The context visitor uses local forward, height and lateral coordinates. The scene supplies the support point and heading. The model returns site-bone solids and a material for the plan marker. The previous fixed garden implement handle was displaced from the hand. The can, fruit basket, umbrella, flying disc and badminton racket now start from the posed grip. Non-court play uses a flying disc. Rest shows a drinking break and indoor use shows a reader holding an open book. Rain protection includes a hood, visor and boots, with the umbrella controlled separately by the caller. The winter stride is shorter than the walking stride.

## Evidence

- `visitor-cases.json` describes twelve activity, clothing and equipment combinations. `visitor-check.ts` renders the posed 1:50 body for each at four translated and rotated placements. Three.js measures upper and lower limb lengths, shoe clearance and equipment bounds. The probe also checks unique IDs, required parts, finite positions, hands at forearm endpoints, both pages against binding and hands, umbrella clearance and twelve distinct paired hand poses. All 48 placements passed in run `20261230T170859219Z-67516-9loikp`.
- `visitor-preview.ts` projects the same meshes for a twelve-figure contact sheet. After visual inspection, the summer footwear was darkened, eyes added and the winter stride shortened. The final sheet was inspected in memory. The contact sheet is a diagnostic flat-colour projection. Its depth sorting can produce small edge artefacts.
- `seasonal-shoe-clearance.ts` checked 64 posed shoes over the eight actual house models in January, April, July and October. All passed, with maximum absolute vertical error 0.002746 m in run `20261230T170859183Z-67511-cvdhak`.

Bounds overlap is a coarse grip check. It does not prove exact surface contact. Indoor and rest support coordinates and time and weather selection are handled by the scene. The figure probe exercises the geometry independently of that selection.

## Plan projection

The visitor returns one 24-point convex contour in plan coordinates. It samples the outermost points of the projected jacket and upper sleeves in the same local frame as the mesh. With an umbrella the canopy takes precedence. The radius is 0.62 m about the hand and shaft, 0.28 m forward and 0.18 m lateral from the support point. The marker omits lower limbs, forearms and equipment outside the upper body, except for the umbrella.

The extended `visitor-check.ts` failed before the contour was added. Run `20261230T173947216Z-80084-6c70ob` then passed all 48 posed placements. Three.js compared each plan polygon’s X and Z limits against the union of the relevant posed mesh bounds at 1:50 and checked winding and convexity. Maximum extent difference was 0.005168 m, below the 0.012 m tolerance. This tests the returned contour. The caller supplies its drawing ID, material and closed polygon flag.

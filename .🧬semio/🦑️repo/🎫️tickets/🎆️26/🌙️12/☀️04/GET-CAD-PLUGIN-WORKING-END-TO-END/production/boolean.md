# 🔀️ Boolean defects, pair table, display tessellation (2026-12-24)

Paths: `CAD` = `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad`, `ANY` = `CAD/🏅️standards/🔖️1/🪆️subsets/✳️any`, `BREP` = `🧰️framework/🔨️modules/🧊️3d/📐️brep`.

## "Die Operation ergab eine leere Form" for box minus sphere

- The kernel cuts the reported solids correctly (run test): 1.90021 m³ left, as OpenCASCADE; also after the persisted snapshot round trip, for four box yaws and 300 boxes perturbed within the panel rounding.
- Cause (read, then confirmed by the coordinator in the browser): the box stayed selected when group 2 was picked, so the cutters were box and sphere. `box − (box ∪ sphere)` is empty; the intersection silently returned the box.
- Fix: `ANY/✏️editor/⚙️engine/🕹️interaction/🧮️edits` `start()` removes the objects of group 1 from group 2. `operand_groups` (same rule) drives the display.
- Tests: two cases in `🧪️tests/🧫️fixtures/🧾️interaction-commits` (+ generator `🌐️languages/🧮️commit-geometry/🐍️.py`, which passes), one unit test in `🧪️tests/🚪️tool-exit`.

## Group display

Objects of group 1 are painted blue (`#0072b2`), of group 2 orange (`#d55e00`); the prompt gains one row per group with role, colour word and object names (`with_group_rows`, `ANY/✏️editor/🎭️modes/✏️edit`). Not seen in a browser.

## Pair table

`BREP/🛠️operations/🔀️boolean/🧪️tests/🔬️ground-pairs` (Rust law + manifold-3d oracle) over `🧫️fixtures/ground-pairs`: 39 pairs of box, cylinder, cone, sphere and torus × union, difference, intersection. Expected volume and area come from OpenCASCADE (`production/ground-pairs-fixture.py` + `ground-pairs-oracle.mjs`); the OpenCASCADE values obey V(A)+V(B)=V(A∪B)+V(A∩B), and the kernel matches them within 2·10⁻³, so it does too.

- Result: all 117 operations agree; no wrong result and no refusal.
- Defect found and fixed: curved × curved pairs took 40 to 100 s each, cone × sphere more than 7 min (debug). The mass quadrature sampled a marched intersection curve with twice its control points (up to 8192) and ear clipped them in cubic time. Now the sampling follows the bend (`💡️queries/📍️location/🗺️uv-polygons`) and `ear_clip` remembers covered corners (`📏mass-properties/🧮️moment-quadrature-and-triangulation`, same triangles). Slowest pair now about 7 s debug (torus × torus).
- OpenCASCADE itself returned an empty intersection for a cone and a torus whose tube centre lies exactly on the cone; that case uses major radius 0.7 instead of 0.75.

## Display

- `drawn_deflection` (`ANY/🧬️schema/📐️geometry`): sag of a 7.5° chord instead of size/500, so round outlines have 48 chords. Sphere r 1.64: 1730 → 6730 triangles, 76 → 370 ms (debug). Drag ghosts are line work and are not tessellated; the finer mesh is paid on commit, on result edges and on export.
- Refusal over the prompt: the result line now sits inside the prompt box above the step (`Window/🟦️.tsx`), and CAD no longer repeats it in the step text.
- Green label contrast: outcome label text uses the semantic ink tokens (`World3dHost/📏️modelling`), which the theme tests hold to 4.5:1.

## Run

- Passed: kernel ground pairs; `cargo check -p semio-s-artifact-cad-cad-editor`; vitest tool-prompt (4), World3d modelling (46), ground-pairs oracle.
- `Window/🧪️tests/🧩️component`: 26 pass, 4 fail ("announces authored titles and localized dock actions", dock tabs, not touched here; not compared with a run without my change).
- Passed (a61a, live CAD and BREP in their clone): interaction commits with the two new boolean cases, interaction lib 126 passed, 2 ignored; seven light binaries 399 of 399.
- Coordinator, browser: box minus sphere with only the sphere in group 2 gives 3.33 m³ left.
- Not run by me: browser.

## Sphere tool prompt left at the radius step (read only, no cause found)

- Every guest path that lands a commit publishes the window transient: the press or release itself, or `engagementSubmit` sent by the `previewResult` hop that finishes the edit; both the plain and the child-edit work complete with the transient when the view names a window, and `ui_scope` is full.
- `previewResult` publishes nothing and does not have to.
- One weak spot that would lose the commit, not leave a stale prompt: a hop that reads the window state from before the press disarms the slot (`want`, `armed &= waiting`).
- Left to check outside the guest: which view (window id) the host attaches to an action it dispatches from an effect, and whether a move computed from the state before the commit is applied after it.

# 🌆️ Reconstruction quality on realistic captures (2026-12-23)

Scenes: 11 generated captures and 5 bad inputs with exact ground truth (fixture `🏭️reconstruction/🧪️tests/🧫️fixtures/🌆️realistic-captures.json`). The repository holds no real photo set of one object. All runs use default document parameters and no calibration; photos go through the product's import, so 12 MP and 48 MP photos reach the engine at 1600×1200.

Columns: cameras = placed / photos (accepted by the blur and movement checks); rot max, centre = camera error after a similarity alignment, centre in % of the object's longest side; surface error = distance of the mesh to any true surface, table and room included; complete = share of the object surface seen by at least 3 photos that lies within 1 % of the mesh; spurious = mesh area farther than 3 % from any true surface; sharp = gradient energy of the rendered mesh against the true view; seam/in = colour step across texture seams / inside charts; time and memory of the engine alone.

## Before any change

Native test build (numeric crates at opt-level 2), one lane at `nice 5`, beside other builds, so times are upper bounds. `phone-walk` contains a pause of about 25 s, which is also its longest unit.

### before
| scene | cameras | rot max ° | centre % | focal % | surf med/p90 % | complete % | spurious % | parts | holes | sharp | seam/in | s | peak MiB | ≥8/≥16 ms, longest | result |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| textured-statue | 32/32 (32) | 0.00 | 0.01 | -0.0 | 20.93/52.90 | 0.0 | 57.9 | 1 | 0 | 0.26 | 13.9/4.0 | 295 | 135 | 233/57, 125 | mesh |
| white-mug | 30/30 (30) | 0.03 | 0.10 | 0.0 | 53.47/109.84 | 1.3 | 83.7 | 1 | 0 | 0.00 | 14.0/3.6 | 307 | 128 | 341/78, 64 | mesh |
| brick-block | 35/36 (36) | 0.01 | 0.02 | 0.0 | 10.30/34.22 | 2.5 | 57.9 | 1 | 0 | 0.12 | 19.2/4.2 | 474 | 138 | 619/179, 124 | mesh |
| marker-cube | 8/30 (30) | 30.15 | 14.82 | 17.6 | 18.82/22.59 | 0.0 | 100.0 | 1 | 0 | 1.42 | 46.9/3.5 | 9 | 10 | 73/24, 50 | mesh |
| exposure-drift | 19/30 (20) | 13.71 | 50.64 | -4.9 | 53.61/110.17 | 0.0 | 96.5 | 1 | 0 | 0.26 | 24.6/7.1 | 170 | 109 | 5/0, 14 | mesh |
| blur-jpeg-lens | 26/30 (26) | 0.01 | 0.03 | 0.0 | 1.17/16.93 | 0.0 | 25.5 | 1 | 0 | 0.02 | 9.6/4.2 | 246 | 117 | 82/15, 60 | mesh |
| phone-walk | 65/90 (65) | 0.76 | 0.72 | -0.1 | 14.95/97.70 | 0.0 | 69.7 | 1 | 0 | 0.43 | 11.9/3.2 | 505 | 149 | 42/9, 25216 | mesh |
| wall-relief | 24/24 (24) | 0.01 | 0.00 | 0.0 | 0.11/0.57 | 99.4 | -0.0 | 1 | 0 | 0.68 | 8.4/4.9 | 199 | 116 | 6/0, 15 | mesh |
| two-passes | 32/40 (40) | 16.39 | 31.73 | -3.1 | 15.47/21.46 | 0.0 | 100.0 | 1 | 0 | 0.59 | 20.4/5.5 | 250 | 132 | 1/0, 12 | mesh |
| large-12mp | 15/16 (16) | 3.67 | 10.20 | -15.3 | 47.65/107.61 | 0.0 | 96.8 | 1 | 0 | 0.00 | 10.9/3.9 | 104 | 108 | 1/0, 10 | mesh |
| large-48mp | 0/8 (8) | – | – | – | –/– | – | – | – | – | – | –/– | 11 | 107 | 0/0, 2 | no camera could be placed: the photos share too few recognisable point |
| too-few | 0/3 (3) | – | – | – | –/– | – | – | – | – | – | –/– | 1 | 84 | 0/0, 1 | no camera could be placed: the photos share too few recognisable point |
| rotation-only | 16/16 (16) | – | – | 0.0 | –/– | – | – | – | – | – | –/– | 115 | 108 | 0/0, 8 | mesh |
| blank-wall | 0/20 (20) | – | – | – | –/– | – | – | – | – | – | –/– | 20 | 108 | 0/0, 1 | no camera could be placed: the photos share too few recognisable point |
| unrelated | 0/12 (10) | – | – | – | –/– | – | – | – | – | – | –/– | 10 | 109 | 0/0, 2 | no camera could be placed: the photos share too few recognisable point |
| all-blurred | 3/30 (30) | 48.50 | 186.14 | 22.0 | 0.00/0.00 | 0.0 | 0.0 | 0 | 0 | 0.00 | 0.0/0.0 | 73 | 109 | 0/0, 3 | mesh |

What the table says:
- The photographed object is missing from the mesh in all scenes with a room around it, even with cameras exact to 0.01°. Only the largest connected surface is kept, and that is the wall. `wall-relief`, where the surface itself is the subject, is 99.4 % complete.
- `exposure-drift`: 10 of 30 photos are refused as blurred because the check measures contrast and dark photos have less of it.
- `marker-cube`, `two-passes`, `exposure-drift`, `large-12mp`: wrong cameras. `large-48mp`: no camera at all from 8 photos.
- `rotation-only` and `all-blurred` end with a mesh and no warning, although no depth can be known or 3 of 30 cameras were placed.

## Causes checked before the fixes

**Lost object.** `🥽️mesh/🏭️pipeline` passes `guarantee_watertight` (on by default) as `keep_largest_component`, and `BoundedCleanPreparation` then keeps only the component with the most faces. Read in the code, not isolated by a run. In a room that is the wall; in `wall-relief` it is the subject.

**48 MP: not the size.** The same 8 photos at 1600×1200 without any 48 MP source fail too, so neither feature scale nor memory is the cause. The photos are 45° apart. Runs up to pose estimation on today's engine:

| Scene (rendered at 1600×1200) | Setting | Cameras | Largest rotation error | Points |
|---|---|---|---|---|
| 8 photos, 45° apart | default | 8/8 | 59° | 1 |
| 8 photos | true focal length | 3/8 | 0.6° | 3 |
| 8 photos | true focal length, 6000 features, ratio 0.9 | 2/8 | 0.02° | 0 |
| 8 photos | tracks of 2 photos allowed | 8/8 | 57° | 748 |
| 16 photos, 22.5° apart | default | 15/16 | 34.8° | 896 |
| 16 photos | true focal length | 16/16 | 0.011° | 1694 |

Two causes: too little overlap at 45° (hardly any point is seen in 3 photos), and the assumed focal length (ratio 1.0, true 0.82), which alone spoils the 16-photo capture.

## Surface and light package, landed 2026-12-24 04:25 (base and live)

Native test build (numeric crates at opt-level 2), default parameters, engine alone, four scenes in parallel (so times are upper bounds).

| scene | cameras | surf med/p90 % | complete % | before % | spurious % | parts | holes | non-manifold | longest unit ms | units ≥16 ms | peak MiB | s |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| textured-statue | 32/32 | 0.08/0.48 | 95.5 | 0.0 | 0.9 | 1 | 0 | 0 | 42 | 86 | 134 | 364 |
| brick-block | 35/36 | 0.15/0.63 | 97.4 | 2.5 | 0.1 | 1 | 0 | 0 | 42 | 136 | 138 | 429 |
| white-mug | 30/30 | 0.34/2.20 | 51.2 | 1.3 | 6.5 | 1 | 0 | 0 | 46 | 219 | 137 | 434 |
| wall-relief | 24/24 | 0.11/0.53 | 99.8 | 99.4 | 0.0 | 1 | 0 | 0 | 21 | 3 | 116 | 158 |

The mug is all there (body, rim, handle) but its blank body is bumpy, and the rendered texture is speckled with unfilled texels. The other 12 scenes have not been remeasured.

Found while landing, and fixed:
- **30 non-manifold edges** (default-parameter run): rim smoothing left vertex pairs about 1e-9 apart, one point at the published `f32` precision. They are welded after the trim and again before texturing (`🧲️welding`).
- **Facade 96.1 %, full example p90 0.1014:** the trim removed four rings of rim below half the median support, which is real surface seen by fewer cameras. Removed (switch-off runs: facade 99.8 %). Surface without observation is already excluded by the extraction's weight floor.

Changed expectations:
- Run fixture `densePoints` 28475 → 34919 and `verdicts` 46319 → 52763: the new fusion support keeps 6444 more dense points, each traced once.
- Run fixture `appendContentOps` 10 → 11 and last-step argument 30 → 31: the larger mesh needs one more content append.
- Half-seen-sphere rim law 1.1 → 1.25 (measured 1.238): the ragged fringe is no longer cut away. Not rerun after the change.

Test state: mesh, dense, reconstruct green; engine green except `mixed_cameras` (camera package); session green except `the_turns_of_a_short_run_keep_the_interactive_ceiling`, which depends on machine load and failed in earlier runs too (alone at load 2–9: 35 of 8114 turns ≥8 ms, worst 12 ms).

<!-- focal-comparison -->
## Focal estimate: landed, package without, package with (2026-12-24)

Landed column: the table above (2026-12-23). The other two: engine round-1 binary of the camera package, nice 15, two at a time; `…` not yet run. Cell: cameras placed/photos (accepted); rot max; centre %; focal %; surface median/p90 %; complete %; result.

| scene | landed | landed 2026-12-24 04:25 (the state to beat) | package without focal estimate | package with focal estimate |
|---|---|---|---|---|
| marker-cube | 8/30 (30); rot 30.15°, centre 14.82, focal 17.6, surf 18.82/22.59, compl 0.0; mesh | not remeasured | 7/30 (30); rot 3.66°, centre 2.99, focal -5.9, surf 3.41/4.38, compl 0.0; mesh | 7/30 (30); rot 3.66°, centre 2.99, focal -5.9, surf 3.41/4.38, compl 0.0; mesh |
| exposure-drift | 19/30 (20); rot 13.71°, centre 50.64, focal -4.9, surf 53.61/110.17, compl 0.0; mesh | not remeasured | 30/30 (30); rot 0.01°, centre 0.02, focal 0.0, surf 0.45/2.62, compl 92.5; mesh | 30/30 (30); rot 0.01°, centre 0.02, focal 0.0, surf 0.48/1.98, compl 92.8; mesh (lens estimated) |
| two-passes | 32/40 (40); rot 16.39°, centre 31.73, focal -3.1, surf 15.47/21.46, compl 0.0; mesh | not remeasured | 40/40 (40); rot 0.01°, centre 0.03, focal -0.0, surf 0.57/2.06, compl 6.1; mesh | 40/40 (40); rot 0.01°, centre 0.03, focal -0.0, surf 0.57/2.07, compl 6.2; mesh (lens estimated) |
| large-12mp | 15/16 (16); rot 3.67°, centre 10.20, focal -15.3, surf 47.65/107.61, compl 0.0; mesh | not remeasured | 16/16 (16); rot 0.01°, centre 0.04, focal 0.1, surf 0.64/2.62, compl 56.5; mesh | 16/16 (16); rot 0.01°, centre 0.04, focal 0.1, surf 0.64/2.64, compl 56.3; mesh (lens estimated) |
| large-48mp | 0/8 (8); rot –°, centre –, focal –, surf –/–, compl –; no camera could be placed: the photos share too few recognisable point | not remeasured | 0/8 (8); rot –°, centre –, focal –, surf –/–, compl –; no camera could be placed: the photos share too few recognisable point | 0/8 (8); rot –°, centre –, focal –, surf –/–, compl –; no camera could be placed: the photos share too few recognisable point |
| textured-statue | 32/32 (32); rot 0.00°, centre 0.01, focal -0.0, surf 20.93/52.90, compl 0.0; mesh | 32/32; surf 0.08/0.48, compl 95.5 | 32/32 (32); rot 0.01°, centre 0.01, focal 0.0, surf 0.34/1.16, compl 96.4; mesh | … |
| white-mug | 30/30 (30); rot 0.03°, centre 0.10, focal 0.0, surf 53.47/109.84, compl 1.3; mesh | 30/30; surf 0.34/2.20, compl 51.2 | 30/30 (30); rot 0.01°, centre 0.03, focal 0.0, surf 0.33/2.54, compl 49.7; mesh | … |
| brick-block | 35/36 (36); rot 0.01°, centre 0.02, focal 0.0, surf 10.30/34.22, compl 2.5; mesh | 35/36; surf 0.15/0.63, compl 97.4 | 36/36 (36); rot 0.00°, centre 0.01, focal 0.0, surf 0.16/0.60, compl 98.1; mesh | … |
| wall-relief | 24/24 (24); rot 0.01°, centre 0.00, focal 0.0, surf 0.11/0.57, compl 99.4; mesh | 24/24; surf 0.11/0.53, compl 99.8 | 24/24 (24); rot 0.01°, centre 0.00, focal 0.0, surf 0.11/0.53, compl 99.8; mesh | … |
| phone-walk | 65/90 (65); rot 0.76°, centre 0.72, focal -0.1, surf 14.95/97.70, compl 0.0; mesh | not remeasured | … | … |
| blur-jpeg-lens | 26/30 (26); rot 0.01°, centre 0.03, focal 0.0, surf 1.17/16.93, compl 0.0; mesh | not remeasured | 8/30 (26); rot 0.04°, centre 0.05, focal -0.0, surf 0.37/2.38, compl 24.6; mesh | … |
| rotation-only | 16/16 (16); rot –°, centre –, focal 0.0, surf –/–, compl –; mesh | not remeasured | 13/16 (16); rot –°, centre –, focal -0.0, surf –/–, compl –; mesh | … |
| all-blurred | 3/30 (30); rot 48.50°, centre 186.14, focal 22.0, surf 0.00/0.00, compl 0.0; mesh | not remeasured | … | … |
| blank-wall | 0/20 (20); rot –°, centre –, focal –, surf –/–, compl –; no camera could be placed: the photos share too few recognisable point | not remeasured | … | … |
| unrelated | 0/12 (10); rot –°, centre –, focal –, surf –/–, compl –; no camera could be placed: the photos share too few recognisable point | not remeasured | … | … |
| too-few | 0/3 (3); rot –°, centre –, focal –, surf –/–, compl –; no camera could be placed: the photos share too few recognisable point | not remeasured | … | … |
| facade-inward | not measured | not remeasured | … | … |

Gate on 2026-12-24 (round-1 binary, without focal estimate): **failed**, the camera package stayed out of that night's component. textured-statue became coarser (surface p90 0.48 → 1.16 %, 31k → 80k triangles); brick-block and white-mug were no worse than 04:25. The focal estimate was no better beyond noise and was removed. Cause of the statue: the meshed region followed how far out the textured table has sparse points (both meshes have the same voxel). two-passes 6 % complete: dense source views were picked by list position. Both fixed in `~/.rb/work/engine/new`, not yet compiled or measured.
<!-- /focal-comparison -->

## Engine package not landable yet (2026-12-25)

Build `engine-round-3`: both accuracy laws red (completeness 0.83 example, 0.878 default; bounds unchanged at 0.9 / 0.1). `engine/new` changed after that build; not compiled.

**Example run:** the first suspect is the truncation band (6 voxels, was 3.7). Now fixed: a voxel or truncation set explicitly is a length again; only the document defaults follow the pixel footprint. Unproven until compiled.

**Default run, cause not found.** By reading the logs:
- The same completeness (0.8781 / 0.8784) with the old lattice (146,680 triangles, 20 cameras) and the new one (30,048, 36): not the lattice, and apparently not the region rule (the older build predates it).
- It passed with the focal estimate in (round 2) and passes on the landed engine. So it lies in what the focal estimate masked: features, camera placement, or what follows from the sparse cloud (region box, dense sources).

**One measurement decides:** `repo capacity run --memory=1500 -- python3 -I <ticket>/🗑️generated/engine-accuracy-stages.py` (default law, landed proxy `quality/bin2` against `engine-round-3`): cameras, sparse/dense/mesh boxes, voxel, components, and coverage of each cube face in height bands for sparse, dense and mesh. Dense points before fusion and sources per view are not in the dump.

**Parts (not yet split into separate trees; shared files need splitting by hunk):**
| part | where |
|---|---|
| camera placement | `📸️sfm/*`, `🌟️feature/*`, `🔬️sparse-stages`, `🩺️capture*`, solver fields in `🏗️engine-core` |
| dense sources | `source_camera_indices` (`🎛️engine-vocabulary`), the `axes` hunk in `🧊️dense-and-meshing-stages` |
| region rule | `ViewReach`/`supported` (vocabulary), `meshing_region`/`view_reaches` (dense stages), `clip_depth_map` (`🧷️capture-priors`) |
| lattice | `lattice_voxel` (vocabulary), `choose_lattice`/`pixel_footprint`/`lattice_facts` (dense stages, engine-core, report) |

Whether camera placement holds all laws alone is unmeasured.

**Turn ceiling:** not green on a quiet Mac. Law: at most 1 per mille of 2 ms slices at 8 ms or more, none at 16 ms. Quietest run: 13 per mille, longest 281 ms (DenseStereo). The landed build fails it too.

### Default miss measured (2026-12-25 02:37): the region rule (part 3)

| default law | landed proxy (`quality/bin2`) | `engine-round-3` |
|---|---|---|
| cameras / rotation median | 36 / 0.169° | 36 / 0.141° |
| sparse / dense points | 1193 / 67870 | 1202 / 65169 |
| triangles / voxel | 132690 / 0.020 | 30048 / 0.040 |
| completeness / mesh p90 | 0.994 / 0.026 | 0.878 / 0.047 |
| non-manifold edges | 6 | 0 |
| dense cloud lowest point (cube half 1) | -1.13 | -0.74 |

The rule applied to the dumped `engine-round-3` cameras keeps 1 % of the side faces at height -0.75 and 89 % at -0.5, although three cameras frame all of them: the reach of 1.2 × median depth cuts the low, farther side of the subject under a raised orbit. The new law cases did not contain a subject of that depth. Parts 1, 2 and 4 without 3 are unmeasured.

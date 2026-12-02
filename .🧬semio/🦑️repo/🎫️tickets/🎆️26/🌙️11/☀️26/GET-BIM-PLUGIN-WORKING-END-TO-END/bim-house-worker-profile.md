# Family House worker CPU profile

The React playground on port 6302 served browser publication `da6266e818314bb03080b19df58decda89eae48a40088b2e5fdecc5cdb174394`. Its core module matches the embedded linker output byte for byte, with core SHA-256 `ec2353293fef91b9cd19ce4935b44d2c04353ce2f30bf65eab0cc2bef23be33e`. There is no name section or DWARF in this WASM build.

`bim-worker-profile.ts` captured five seconds of Chromium V8 CPU samples while the Home screen still showed `No example` with zero canvases. `bim-worker-profile-stacks.ts` measured 21,999 WASM samples. 20,924 samples included a common cold inference stack. Matching full normalized function bodies of the same size in linker input archives identified these functions from the same publication.

| Core function | Rust symbol |
|---|---|
| 43328 | BIM editor `play_app::render_body` |
| 43243 | BIM inference `instance::with_view_inference` |
| 208543 | `ModelInferenceSession::try_sync` |
| 208532 | `ModelInferenceSession::step_cold` |
| 206407 | `step_field_cold` for the whole model graph |
| 207470 | Graph `compute::value` |
| 211736 | `view_linework::view_of` |
| 211737 | `vertical::vertical_view` |
| 224754 | `hidden_lines::faces` |
| 224544 | `2d_regions::run<BlockingTurns>` |
| 223305 | The `BlockingTurns` effect call for `BooleanProgress` |

This rules out plan canvas serialization as the work being executed during this capture. The stall occurs while constructing a vertical view as part of the initial full inference requested by the plan surface. Frequent descendant frames mapped to the Boolean arrangement's retained numeric scratch index. A near match identified `BooleanJob::intersect` (972 of 975 normalized bytes). The exact samples do not establish which individual body triggered the union or whether the arrangement is making forward progress. Chromium accepted remote debugger attachment to all four shard workers, but none produced a pause event within eight seconds. A separate probe runs a diagnostic-only copy of the exact core with entry hooks for `faces`, `region_boolean`, and `run` to capture the failing inputs. Normal browser smoke continues to use the published bytes.

The probe captured 265 body entries and 394 Boolean run entries. The final body was the Family House ground bay wall, `w-g-bay`, with 48,980 clipped triangles and capacity 65,536. The following Boolean entered `regions::run` and did not return before the capture deadline. The editor still showed no example and mounted zero canvases. The observed Body layout matches the exact compiler's predicted element string and triangle vector fields.

Source inspection found that the solid extrusion calculates a subdivision count by multiplying angular sweep by wall axis length and dividing by an angular step. This makes the tessellation depend on the input's length unit even when the shape and tolerance are scaled together. For the Family Bay dimensions, the angular sagitta permits about 95 stations, whereas the old calculation uses roughly 328 before per-layer slicing and view clipping. The same defect can undersample short walls. The source regression checks the maximum sagitta and equal normalized triangle counts for three uniform scales of the committed curved-wall-with-window fixture.

All 38 native geometry-solids tests passed with the angular correction, including the three-scale regression. The independent GEOS oracle measured 397 cells at each scale. A separate exact angular-only WASM diagnostic reached body 426 and Boolean run 525 in 55 seconds. Its three traced ground bay views had 14,292 clipped triangles per body and advanced through their unions. The last call entered the upper bay wall's union with 14,292 clipped triangles while the shell still showed no example and no canvas. This identifies more work after the angular fix.

The same curved-wall fixture also ran through the compiled extrusion entry point in Bun. The original core generated 4,772, 76,124 and 152,240 triangles at the three scales and failed the shortest-scale sagitta check. The angular-only core generated 9,708 triangles at each scale and passed all chord checks. The diagnostic only exposes the linked extrusion entry point to the harness. [WASM diagnostic patch](bim-angular-wasm-diagnostic.md)

| Ground bay union | Input contours | Input edges | Edge occurrences after exact opposing cancellation |
|---|---:|---:|---:|
| 394 | 5,384 | 16,368 | 1,480 |
| 424 | 3,205 | 10,095 | 1,539 |
| 524 | 2,950 | 9,272 | 1,566 |

Each measurement compares exactly equal endpoints with reversed directions in the same nonzero operand. Opposite traversals have zero net winding. Junctions and repeated directed traversals must retain their multiplicity when reconstructing closed contours for the arrangement. The fixture and implementation are in progress.

The script `bim-wasm-profile-symbols.py` reads each rlib from the same compilation's Cargo artifact records and matches relocatable function bytes with padded LEB values normalized. The exact matches above are distinct within the searched archives. Use the script's near output as supporting evidence only.

[Linker and browser core identity](bim-profiler-symbols.md), [Blocking Boolean driver](bim-hidden-lines-liveness.md), [Existing independent projected silhouette oracle](bim-projected-faces-audit.md)

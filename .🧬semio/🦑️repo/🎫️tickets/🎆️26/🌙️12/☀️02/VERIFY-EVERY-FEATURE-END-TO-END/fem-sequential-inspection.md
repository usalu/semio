# FEM sequential inspection verification

The sequential inspection sweeps ran against the existing FEM React previews in both dimensions. They reached actual editable model rows. The initial probes passed selection and changes to elements, materials, supports, regions, solids, and several loads, and exposed a re-selection test problem after changing an entity name.

The test previously tried to derive an ID from the rendered row label, then required a change to the Inspector's ID. Labels such as Steel S235 and HEA 200 do not start with the ID, and selecting a row that is already selected correctly leaves the Inspector ID unchanged. The live browser exposed stable scoped row IDs and explicit aria-selected state. Materials, Sections and Load Cases were confirmed against both renderers, including the Inspector IDs steel, chs76 or hea200, and dead.

The shared test now requires the selected tree row and its corresponding Inspector identity. Sequential material and section checks then passed in both editors. Young's Modulus changed from 210000000000 to 205000000000 in each app. The 3D shear modulus changed from 80770000000 to 80000000000. Density changed from 7850 to 7800 in both. The 2D section area and second moment passed; in 3D the section area, Iy, Iz and torsion constant passed.

The first rerun exposed a false positive where a custom slider moved Poisson ratio to zero but the test accepted any change. The harness now uses its actual ArrowUp and ArrowDown keyboard paths and requires the requested readback. A repeat in both editors changed 0.3 to exactly 0.25, with the material rename and density change in the same sessions. No app implementation changed for these harness fixes.

The initial 2D member load attempt left Execute disabled because the harness supplied a retired scalar argument and field. The declared 2D contract requires Wy and supports Wx, with separate Inspector fields. Both dimensions now use typed component arguments. The focused add and edit replays are active. The 3D section-assignment case previously skipped because the Demo offered one section. It now creates a second through the normal command and checks assignment to the inspected member. Its browser replay and the focused load-case and combination switchbacks are active.

## Parallel product checks

The Procedural formats and typed renderer composition rerun reported 8 passes and 1 skip. The skip requires the absent native glTF export artifact. The direct scene-import case matched Three.js transforms. [Procedural evidence](generation3d-scene-import-current.md)

The normal Hub backup and restore run is traversing the project graph. Its prior failure named an import that the live format-stamps module no longer has. Hub collaboration remains unverified. [Hub audit](hub-collaboration-retirement-audit.md)

The native WFC Bitmap and Grid2D transcripts contain unresolved import failures. Both imports have ordinary manifest dependency edges in the live workspace and appear in the exact workspace lockfiles. The failed runs began before those input files were last updated. Fresh locked runs are the outstanding check; an additional dependency edit would duplicate the live declarations.

## Directed browser replay results

The focused member-load runs passed every declared verdict, four in 2D and five in 3D including startup. Both editors added a member UDL from the Command panel, then read back the edited Wx and Wy values. The 3D editor also read back Wz. A separate add command increased the visible member-load roster in both dimensions, with zero console errors for either command.

The focused load-case and combination runs passed all thirteen verdicts across 2D and 3D, including startup. After renaming the load case, both editors switched Self Weight from true to false. Both renamed the combination and changed a coefficient to 1.4. Both increased the term count from one to two, and 3D removed a term before re-adding it.

The managed FEM 3D dev entry reached the shared component product lease queue. The earlier component iteration owns that lease and is still emitting provenance progress. The two preview hosts remain available while the canonical command waits.

The dedicated 3D section-assignment browser replay passed. It created a second section and changed the selected member from HEA 200 to Inspection section. The boot and assignment both passed, and the runner exited zero.

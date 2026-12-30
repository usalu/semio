# Site model and projection checks

The archive seasonal hook composes a view of each house from the authored body and the site model. This keeps the original structural and thermal lists intact. Realistic material colours, the five rendition palettes, site and roof plans, and the ordinary plan, front and side views share the same positions. Explicit sectional drawings retain the architectural cut. The additions are illustrative. Reading a raw catalog JSON file alone does not materialise this model.

## Planting and use

The parcel model includes 24 planting beds and 24 edging courses. Each follows its local grade. The uphill and downhill elevations at the first section determine which side receives the edge. Straight courses suit the two urban gardens and the steeper slopes. Curves widen the planting composition beside the courtyard, veranda, orchard and Atlantic garden. The eight finish schemes pair the planting substrate with brick, limestone, oak, dry stone, schist, gneiss, weathering steel or fieldstone. Dimensions run from 0.86 to 1.82 m in bed width and from 55 to 260 mm in exposed edging height. The printable site model stops at the parcel boundary.

## Optional 3D surroundings

The bilingual **Show landscape in model** control is available in non-analytic model views without airflow overlays. The initial setting keeps the original parcel framing. Turning it on appends a 16 m design study at the view-facing edge of the parcel. The eight studies depict the Scheldt meadow with a drainage channel, a limestone garrigue bench, the heath with a birch edge, lake-facing vineyard terraces, the stepped schist slope, a riverside orchard, a sheltered allotment garden and a rocky bay. Nearby water edges, terrace heights, plants and paths are authored architectural context. Their placement and distance do not describe surveyed surroundings.

The [regional relief study](REGIONAL-RELIEF.md) translates five forward EU-DEM v1.1 bearings into muted facets visible in the site outlook. At each bearing the maximum sampled rise divided by ground distance sets the angle from the authored eye. The calculation subtracts the source's measured origin elevation from each valid elevation. Missing sample cells are excluded and a fully missing bearing leaves a break. This coarse visual cue omits unsampled peaks, curvature and refraction. Data adapted from EU-DEM v1.1, produced with EU funding, via Open Topo Data. The control carries this credit and the foreground caveat.

The layer only extends the viewer body and the current illustrated rendition. It preserves the authored drawing objects, thermal and structure lists, other analysis views and the existing export path. The stable appearance key distinguishes month, activity, surface finish and the optional display layer. Following coordinate refinement, `landscape.test.ts` passed all eight houses with 7,006 assertions. Tests cover evaluated pose frames, finite meshes, orientation and extent of geometry, independent Three.js triangle checks, independent elevation angles and styled material coverage. Browser rendering was not inspected in this check.

The final seasonal and palette run passed all 8 houses and 3,152 assertions. Three.js checked the projected areas of all planting and edging surfaces and both compass directions. Separate checks cover oriented mesh closure and bed widths. The mesh support run found one 10 mm overshoot at the Douro plot edge. The affected bed moved 100 mm inwards and the rerun passed both affected cases. All eight sites now pass lawn-contact probes at the base vertices. The scoped strict TypeScript check found no model diagnostics.

Each plot has separate tree locations and mixed borders. The species calendar controls the six strata. Deciduous trees retain trunks and lateral branches in winter. The planted banks use local terrace and slope equations. Site plans distinguish the two bearings with separate N and View or Blick needles. Daylight and weather select outdoor activity, with walking, tending plants, ball play, harvest, snow clothing and shelter. Garden figures are compact static poses. The daylight visibility calculation shares the selected local year, month, day and hour with the lighting controls. The archive weather model's precipitation ratio is a seasonal proxy.

## Photovoltaics

The roof plates are 1.62 × 1.00 m on a 1.72 × 1.27 m grid. Their centres stand 0.32 m above the roof surface, leaving 0.10 m and 0.27 m nominal grid gaps for separation, water passage and cable routing. Each roof plate is inclined 12° toward geographic south irrespective of the grid axis. Footings, module faces and bus bars are modeled. Grids occupy selected clear areas, with the Douro lower rack beyond its rooflight, the Wachau array following its rotated top box, the Connemara racks on both the stair enclosure and unoccupied upper strip, and open playing courts left free. Sculpture modules follow the individual folds and radial arms of each artwork. Access is from the unoccupied surrounding roof areas. The model omits detailed drainage, wiring and fixings, and is not an installation or code compliance design.

| House | Roof modules | Garden array | Modules |
| --- | ---: | --- | ---: |
| Corner football | 0 | Fan | 5 |
| Courtyard pool | 46 | Pergola | 6 |
| Garden veranda | 39 | Butterfly | 4 |
| Hillside badminton | 0 | Sail | 3 |
| Slope cantilever | 36 | — | 0 |
| Stacked box | 24 | Helix | 6 |
| Street court | 0 | Wave | 5 |
| Twin cantilever | 16 | Wing | 4 |

## Weather appearance

The season hook selects a finish band before memoising the house view. A rain share above 1.2 mixes exposed materials 30% toward dark slate. A lying snow depth above 20 mm takes priority and mixes them 88% toward snow white. Other values keep the authored colours. The affected material identifiers are lawn, gravel, asphalt, paving, roof-gravel, roof-finish, roof-turf, roofing and court-surface. Each rendition maps these materials to its own closest palette entries. This is a material-level visual approximation. It does not simulate accumulation, runoff, shelter or depth geometry. Untagged or mixed-use materials remain unchanged, including concrete and larch. The supplied figures, roof panels, marked courts and thermal inputs retain their original geometry and physical properties.

The follow-up run of `context.test.ts` passed 8 cases and 2,060 assertions. Three.js independently checks the three sRGB blends, alongside tests of all five snow palettes, original soil and thermal list identity, and identical PV geometry. The scoped strict TypeScript check reported no model diagnostics.

## Verification

The native print checks in `context.test.ts` use the archive’s Office Laser profile with a 180 second test timeout. The 16 ordinary 1:500 representations and the 16 separate 1:500 site plans all pass for January and July. The July Corner football elevations reproduced the small-feature failures at 1:100 and 1:200 and passed at both scales after simplification. These two finer scales were sampled on that house only. This check did not establish print suitability of every scale and date.

The realistic and five stylised elevations share the same paper-size decision. Where a 24 mm grass tip cannot accommodate two 0.13 mm outlines and a 0.15 mm ink gap, the planting beds, understory and individual figures remain in plan and the full 3D model. Elevations show canopy masses behind the building with centre lines for branches and slender PV supports. The finest 1:50 elevations retain full detail. The winter Garden veranda butterfly module spacing increased to 1.90 m in the year-round model to separate adjacent profiles on paper.

The Hillside badminton winter and summer 1:500 site plans initially failed the Office Laser gap check. Increasing the three sails’ centre spacing from 1.27 m to 1.52 m in the shared model kept the original mast, staggered heights, tilt, direction and module sizes. Both native `depictDrawing` calls now pass the print resolver. The two seasonal drawings, projected geometry and mesh support checks passed together with 232 assertions.

The roof check independently projects the eight corners of each full-thickness module onto the ground. It tests every pair on each house along the perpendiculars to each projected box edge, with a minimum separating gap of 50 mm. The panel orientation starts on the rack grid and tilts about the geographic east–west axis without turning the long edge in plan to follow south. All 161 standard modules passed. The minimum clearances were 125.0 mm at Courtyard pool, 108.5 mm at Garden veranda, 124.9 mm at Slope cantilever, 100.0 mm at Stacked box and 108.5 mm at Twin cantilever. At all 1,288 projected corner samples the topmost existing solid was a roof surface at the mounting elevation within 8 mm. These point tests do not certify roof edge servicing distances or continuous clearance under the whole panel.

The ticket tests `context.test.ts` and `context-ground.test.ts` passed together with 16 cases and 1,868 assertions. Three.js independently projects the panel triangles and checks the plan area and true-south inclination. The language-neutral fixture covers January, April, July and October and six plant roles. Tests check all five illustration palettes and basic activity gating. The second test tessellates every 1:50 body and casts vertical probes against the existing authored solids at trunks, first stems, PV support centres and shoe locations. This checks support heights within 8 mm. It does not certify every canopy, sightline, service clearance, graphical annotation or weather instant.

## Final visual review

The [visual audit](context-visual-audit.md) inspected eight native 1:500 site drawings and eight fitted 1:200 software-rendered 3D views with landscape enabled. The final images showed both additional roof fields and the revised courtyard array, the lake beyond the vineyard terraces, and open areas between the revised heath and garrigue plantings. The checked model comprises 161 conventional roof modules and 33 modules across seven distinct sculptures. Native context and print checks passed 34 cases, roof and ground placement passed 8 cases, and the final landscape revision passed 8 cases. A scoped strict TypeScript check found no house module diagnostics. This review used controlled lighting and the software renderer. Browser rendering and the many seasonal variants were outside this visual sample.

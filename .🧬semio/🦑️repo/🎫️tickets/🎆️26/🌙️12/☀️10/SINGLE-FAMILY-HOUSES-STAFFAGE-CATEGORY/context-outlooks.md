# Terrace sightlines and authored eye positions

## Method

The retained `context-eyes.ts` lists the posed bounds of relevant glazing, loggias, terraces and pool surfaces. The retained `context-rays.ts` reads each site outlook and probes the full 1:50 posed body with the July planting, a walking figure and optional regional surroundings. Both scripts accept optional house-name prefixes. The coordinate system uses X and Z in plan and Y vertically, in metres. The heading comes from the principal true bearing and the site's model north rotation. Depression is measured down from horizontal. The checks use a 45 m horizontal range and a reverse 10 m probe. In the table, clear means the principal ray met no solid in that range. The check is confined to the modeled scene. It makes no claim about views across real neighbouring land.

| House | Standing eye X, Y, Z | Depression | Support and top level | Opening or outlook |
| --- | --- | ---: | --- | --- |
| Corner Football | 1.1, 5, 0.8 | 5° | loggia-east-deck 3.40 | Clear beyond the east loggia. Sliding child-room pane 0.97 m behind. |
| Courtyard Pool | 19.9, 2.50, 6.75 | 5° | loggia-deck 0.90 | Clear at the front of the dining loggia, with glass-loggia-fixed behind. The earlier point at X 19 and Z 7.3 stood on the table and was discarded. |
| Garden Veranda | 3.8, 2.58, 0.7 | 5° | deck-boards-bar 0.98 | Clear from the deck toward the heath, with e-wing-o4-glass behind. |
| Hillside Badminton | 1.2, 10.75, −11 | 25° | top-floor-finish 9.10 | The upper loggia looks over the guard toward Lake Geneva, with top-front-pane-3-glass 1.60 m behind. |
| Slope Cantilever | 9.45, 4.95, 0.7 | 25° | cantilever-slab-finish 3.35 | The loggia looks down toward the Douro terraces. The glazing-panel-east-glass pane is 1.93 m behind. |
| Stacked Box | −1.5, −1.15, −5.7 | 5° | veranda-board-05 −2.75 | Clear from the lower veranda across the pool toward the orchard. |
| Street Court | −11.6, 1.75, 0 | 8° | veranda-board 0.15 | The garden axis passes between the wave supports through the gate and touches the path landscape-allotment-34 at 12.32 m. |
| Twin Cantilever | 7.5, 5, 8.52 | 12° | loggia-deck 3.40 | Clear across the pool toward the bay with loggia-door-glass 0.78 m behind. |

## Verification

The `outlook` option in `context-preview.ts` uses the application's cameraAtOutlook function and site-specific eye, view direction and depression. It takes the fitted scene extent as the camera scale. The scene uses the realistic 1:200 body, regional landscape, local 13:00 sun and the garden stage on 21 July 2028. The review uses the reference annual flowering curve and a fixed cloud setting of 0.2. The command below requests normal capacity.

```sh
repo tools exec bun -- ./.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️10/SINGLE-FAMILY-HOUSES-STAFFAGE-CATEGORY/context-preview.ts garden-veranda/7/outlook stacked-box/7/outlook
```

### Eye-level software projection

The first two 1:200 images showed walls and furniture filling the frame. The same defect at 1:50 and clear rays in the authored coordinates at both scales isolated a coordinate-frame discrepancy. The volume conversion swaps X and Z as it takes staffage points into the neutral renderer. The camera and lighting now use the same conversion. The reproduction passes the original site eye and heading to the application camera with no extra swap.

The corrected 1:200 stills for Garden Veranda and Stacked Box were rendered at 960 × 720 and visually inspected. The first view shows the veranda edge at left and looks between birch groups toward the heath and a path. The second looks across the pool and low border between the orchard groups. The distant elevation trace is visibly diagrammatic. The renderer reported eyes at (0.7, 2.58, 3.8) and (−5.7, −1.15, −1.5). A Three.js ray cast into the resolved scene found no centre-ray intersections for these views. The common frame correction resolved the obstruction without forcing a different model scale.

The eight site.outlook records passed coordinate, bilingual label, depression and support checks in the retained ray script. The ray from each eye vertically downward was verified against the support triangles with Three.js, agreeing with the native scene column within 1 mm. All eight final principal rays matched the cases above. The separate landscape suite passed 9 cases with 6,912 assertions including 68 corridor rays. The scoped strict TypeScript pass reported no diagnostics in the house context, landscape or house-context test adapter.

The 1:50 rerun used the same inputs with `/50` appended to each specification. The 1:50 frame added the patterned veneer and window frame at the Garden Veranda left edge. Both images retained the principal openings verified at 1:200. The script tested the renderer eye against the expected neutral coordinates with a tolerance of 0.01 mm. The reviewed 1:200 and 1:50 pairs were removed after inspection.

## Physical corrections

The first interior eye at Slope Cantilever cleared the guard at 8° but filled much of the frame with grey glazing. At 12° the safety-glass guard lay 3.15 m along the ray beyond the room window. The revised position uses the same floor finish, 2.65 m farther out on the loggia. At Hillside the eye moved 0.80 m toward the front of the upper loggia. Both axes now clear the guards at 25° depression with a 60° vertical field. In Street Court the veranda eye moved to Z zero and the PV wave shifted by half a module pitch (0.635 m), opening the centreline between two supports.

The six remaining 1:200 baseline images in run `20261230T035100155Z-43449-k38pgl` were reviewed and removed. On 21 January under controlled snow, Corner Football showed the drainage channel and a bare tree, Hillside showed little more than a strip of water beneath the snowy horizon, and Street Court placed a post beside the centreline. On 21 July Courtyard Pool opened over grouped shrubs, Slope was obscured by the tint of the glazing, and Twin looked between low stone walls toward the sea and rocks. The floating profile line visible in those images led to the [new relief treatment](REGIONAL-RELIEF.md). It appears only from the site outlook. This keeps the geometry clear of reverse views in the fitted overview. The parcel, landscape and outlook carry different model cache tags. All eight revised sightline checks passed and the separate nine landscape cases passed 7,752 assertions.

The optional fifth argument field `normal` selects the local climate normals with the actual solar position on the chosen date. For example `garden-veranda/7/plan/500/normal` was rendered and reviewed at 1:500. It selected a clear ground finish and play at solar elevation 57.16°, daily precipitation 2.49 mm and cloud fraction 0.683. The default retains the controlled snow and cloud settings used in the baseline. Both modes are design studies, not historical reconstructions.

The original birch row blocked the Garden Veranda centre at 25.19 m and both directions 8° off-centre. Two staggered groups of seven and six birches now frame the opening. The final level rays at ±15° still encounter trees.

The original Stacked Box orchard blocked the centre at 15.90 m. A lower 5° ray hit a dwarf cherry group on the cross-border at 12.30 m. The revised orchard keeps three trees on each of the three steps, moving the trunks away from the pool centreline. The 6 m middle length of the 19 m border now uses Teucrium montanum in the higher shrub positions. Other flowering, grass and accent positions remain intact.

The two targeted landscape tests initially failed against the central planting. The revised checks use the repository ray kernel to test 17 headings spaced by 1° at each of two depressions, 0° and 5°. They include the parcel plants and nearby landscape, excluding the thin measured skyline trace. A level ray 8° off-centre at Stacked Box still meets the drawn skyline at 31.56 m. The 13 selected ground, print, appearance and landscape checks passed with 2,902 assertions. No rendering, measured terrain elevation changes or survey work were involved.

## Site outlook in the viewer

The final software review uses standard capacity admission for these two independent commands. Run `20261230T040612731Z-62904-46hyaj` covers the steep pair and run `20261230T042159800Z-16624-i3yumv` covers the gate. These are separate from the controlled eight-view baseline.

The July normal-weather pair completed successfully and both 960 × 720 images were inspected. The Lavaux upper loggia now frames vineyard terraces, a blue band of Lake Geneva and layered terrain reaching the sky. From the Douro loggia, stepped rows and the lateral fall of the hills are visible without an intervening pane. Neither view shows a detached horizon line. The foreground vineyard rows and trellis posts are schematic, as are the faceted contours between measured bearings. The reviewed pair was removed.

The July Amager view also completed and was inspected. The path through the hedge sits centrally between the wave supports, with a purple and white herbaceous border, low ground cover and a clipped shrub in front. The reviewed PNG was removed.

The five other 1:200 normal-weather views in `20261230T043718938Z-50487-z2z5ua` completed and were inspected. May in Montpellier showed pink flowering shrubs with pale limestone. July in the Veluwe framed the heath path between birches and the left edge of the veranda. April in the Wachau showed the pool, a low central strip and orchard groups to left and right. June in Ghent showed a channel through the meadow. August in Connemara showed a rocky bay between walls. In the last two a nearly flat grey distant surface was too dominant. The follow-up retained measured horizon angles, extended the foreground in perspective and changed its colour.

The final Connemara and Ghent read-back in `20261230T043957248Z-93169-zkeb69` completed successfully. The bay now continues in teal to a thin low horizon and the meadow continues in sage behind the channel. The compressed surfaces retain a visible tonal transition, especially a dark horizontal seam on the bay. The 1:200 normal-weather review therefore covers all eight outlooks with one selected month per site. It does not cover every month or every sky state.

```sh
repo tools exec bun -- ./.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️10/SINGLE-FAMILY-HOUSES-STAFFAGE-CATEGORY/context-preview.ts corner-football/6/outlook/200/normal courtyard-pool/5/outlook/200/normal garden-veranda/7/outlook/200/normal stacked-box/4/outlook/200/normal twin-cantilever/8/outlook/200/normal
repo tools exec bun -- ./.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️10/SINGLE-FAMILY-HOUSES-STAFFAGE-CATEGORY/context-preview.ts twin-cantilever/8/outlook/200/normal corner-football/6/outlook/200/normal
```

```sh
repo tools exec bun -- ./.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️10/SINGLE-FAMILY-HOUSES-STAFFAGE-CATEGORY/context-preview.ts slope-cantilever/7/outlook/200/normal hillside-badminton/7/outlook/200/normal
repo tools exec bun -- ./.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️10/SINGLE-FAMILY-HOUSES-STAFFAGE-CATEGORY/context-preview.ts street-court/7/outlook/200/normal
```

Every house carries an eye position in model metres, a downward angle, a localized place name, and the identifier of the authored surface beneath the eye. On a house's 3D model page, the outlook control switches to that eye, looking along the site's design bearing with its surroundings visible. The address uses `look=site` and restores the outlook on reload. A standard camera exits the outlook and returns to the previous landscape toggle setting. The surroundings include designed foreground geometry and a compressed regional relief profile.

The eight camera eyes and center rays passed an independent Three.js projection comparison against the native camera. The site catalog validated with Ajv. The outlook address round-tripped and selecting the standard plan camera removed `look=site`. The updated browser scenario also checks the outlook, reload, and restoration of the parcel after a standard camera is chosen. It still needs a ready preview.

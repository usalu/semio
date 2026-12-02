# Ridden and pushed equipment contacts

## Electric scooter kick-start

The original action spun the tyres through 3.237 m of circumferential travel while both wheel centres stayed at fixed world positions. The pushing foot moved almost 400 mm during its declared plant and the opposite sole left its deck height by up to 58 mm. The target sequence separates the initial wait, the forward placement of the kicking foot, the planted push, and the return to the deck as the motor engages. The 108 mm radius wheels and physical 157 mm deck top are the dimensional references.

## Parent lifting the stroller over a kerb

The previous rear tyres rose as much as 78.62 mm although their contacts stayed active throughout. The original final frame returned the front tyres to road level. A 100 mm test kerb defines the destination. The component is independently reusable and contains no host pavement geometry. The front wheel must clear the reference edge before settling on its top, with both rear wheels remaining on the lower road. The two hand placements are measured independently from the wheel centres.

## Parent checking the child

Both shoes and all four wheels have continuous support declarations. The original feet drifted 34–46 mm while the parent stooped to the blanket. Keeping the right hand on the bar leaves the left hand free to reach into the stroller.

## Walker parking the bicycle

The initial scan found 42 mm of shoe movement while the soles were marked planted, and 62 mm of stand-pad translation under declared load. The carrier shares its bicycle and stand dimensions with the independently verified city bicycle. The target separates air travel of the stand from its loaded pivot about the ground.

## Electric scooter cruise

The authored loop lasts 2.9292 seconds. With 24 turns per loop and a measured 108 mm tyre radius, the world-space forward speed is 5.559885400864 m/s and the travel is 16.286016316209 m. The native world evaluation and independent circumference agree to 7.2 × 10⁻¹⁵ m across 401 samples. Lateral travel is zero. Three native world-space 3D model replays (Realistic, Goofy and Manga) agree with the independent anchor matrices to 3.56 × 10⁻¹⁵ m. Grip positions vary by 0.0121 mm relative to the deck and sole anchors by 0.214 mm.

## Loaded bicycle stand

In the revised parking action both feet touch down at 2.600 s with 72.501° of deployment. The parent frame then moves 132.04 mm rearward and pitches by 1.960°, lifting the rear wheel 38.83 mm. At 3.450 s the stand reaches 106.4° and the bicycle holds. The maximum measured walker shoe, loaded stand-pad and handle grip displacements across the 200 Hz action are 0.265 mm, 0.100 mm and 0.101 mm respectively. There are paired stand legs and pivot lugs in the five styled renditions. Three-dimensional triangle intersections confirm the upper lugs reach an actual structural frame member and the lower lugs enclose their pivots at every authored scale. The five 1:50 native model exports place the pad vertices within 2 × 10⁻¹⁶ m of the two independently transformed anchors.

## Verification inputs

The language-neutral fixtures are `ride-support-vectors.json`, `parked-support-vectors.json` and `vehicle-stand-vectors.json`. `ride-support.ts` and `parked-support.ts` evaluate native frame and anchor trajectories through the phases, including both sides of touchdown. `ride-support-mesh.ts` tessellates actual shoe and tyre surfaces through the stroke. `ride-model.ts` independently transforms local support and hand points with Three.js matrices during native model replay. The visual comparisons sample native elevations and front views through wait, lift, preload, touchdown and loaded hold.

## Measured final contacts

| Action | Native anchor and support results | Actual geometry |
| --- | --- | --- |
| Scooter kick-start | 3.200 m forward. The pushing sole plants at 1.15 s, the heel releases at 1.48 s and the ball releases at 1.90 s. Maximum ball displacement during a plant is 1.967 mm. The returning ball reaches 214.81 mm above the road. Opposite shoe deviation is 0.590 mm and grip drift is 0.009 mm. Accumulated absolute tread slip is 0.225 mm. | The shoe rear and forefoot flex independently about the ball. Across six renditions and four scales, the actual right shoe ranges from −0.474 to +0.082 mm relative to its active support. The left deck shoe stays within 0.327 mm. Both tread meshes agree with the road plane within 0.316 mm. |
| Stroller kerb lift | Rear tyre and support errors are below 0.099 mm. The front tread rises 157.33 mm, clears the edge at x = 1.41 m and settles on the 100 mm upper pavement at 2.20 s. The maximum measured corner intrusion is 0.046 mm. Loaded rear-wheel rotation agrees with translation to 0.009 mm. Both hand placements stay within 0.001 mm in the push-bar frame. | Across all 24 rendition/scale choices the modelled rear tyres meet the lower road within 1.412 mm and the front tyres meet each level within 1.410 mm. The elevation evidence includes the test kerb at its world coordinates. |
| Stroller stop and child check | Across 1,601 native frames the two soles drift by at most 0.0024 mm, the four tyre supports by 0.0054 mm, and the right bar grip by 0.0034 mm. The left hand releases the bar during the reach, with the original child and hood response retained. | Native and styled elevation and front sequences show the parent leaning toward the seated child with the tyres on the lower road. |

Three native asset documents and all fifteen associated style documents passed schema and semantic validation. Each of the four contact actions was also replayed through independently transformed native 3D anchor points in Realistic, Goofy and Manga, with a maximum discrepancy of 1.94 × 10⁻¹⁵ m. Fifteen native image strips cover the five actions across the three representative renditions. The bicycle’s Manga strip uses 1:100 because the office-laser profile declares its 1:200 depiction unsuitable; its 1:200 volume was checked independently. The 100 mm reference kerb is supplied by the verification scene. A host inserting this reusable asset must provide the matching road and pavement surfaces.

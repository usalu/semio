# Corner Football fan and sculpture clearance

The [initial PV audit](pv-roof-audit.md) identified overlaps in the Corner fan. The new permanent house-context test reproduced the failure on full-thickness module geometry. Widening the radial placement alone left panels too near the master loggia and west soffit. The original ground contact test was insufficient to detect those intersections. A 2.05 m trial radius also failed the check with individually padded oriented boxes.

## Spring solar correction

The fan now stands on open lawn at X 3 m, Z −8.8 m. The former X 21 m, Z 12.2 m placement left the five panels behind the building relative to the spring sun. The radius, common mast, support anchors, module widths and thicknesses, individual sweep and tilt angles, planting and building orientation remain unchanged. The site drawing and posed model take the same new positions.

The independent Three.js solar probe sampled 30 positions on each of the five front faces at 1:50, using Ghent local time on the 21st of each stated month in 2026. Blocked samples include the modules’ own busbars.

| Time | Blocked before | Blocked after |
| --- | ---: | ---: |
| March noon | 138/150 | 0/150 |
| March 15:00 | 150/150 | 3/150 |
| June noon | 0/150 | 0/150 |
| December noon | 150/150 | 3/150 |

The remaining three afternoon hits are on module 4’s own busbar. In December the hits are on module 0’s own busbar. No house or planting blocks the revised samples. Independent repeat run 20261230T074848568Z-32718-sy041n confirmed the result. These are geometric samples, not an annual yield estimate.

The revised Corner-only ground and sculpture checks passed 81 assertions. In July, the 16 assembly bounds stayed at least 1.00329 m from all 652 modeled planting bounds. The nearest pair was panel 4 and the first maple’s crown 1. The assembly clears the street-side lawn edge by 0.23063 m, the mast leaves 1.06003 m to the paved terrace edge, and every component except the mast stays above 2.1 m. Ground columns under the footprint corners reach lawn. The symmetric padded-box separation remains 0.10516 m. A July 1:500 native site plan confirmed the fan clears bed C and its marker. These are model checks and do not establish statutory setbacks or certify installation.

## Earlier geometry study

The previous mast stood on open lawn at X 21 m, Z 12.2 m. The revised radius is 2.18 m. The centre panel faces geographic south and the other four modules open at 35° intervals to either side. Each 0.76 × 1.65 m panel retains the 28° tilt, 50 mm thickness and graded heights of the original design. The mast and support arms use the common panel and mast anchors. The site drawing and posed model take the same new positions. The roof fields are unchanged.

## Measurements

The July clearance check paired the 16 fan components with 612 individual planting meshes in the posed 1:50 model. Their world-aligned bounding boxes had a minimum separating distance of 0.49014 m, between the first fan panel and the fourth tree's crown group 4. This conservative lower bound excludes intersections with the planting in that sample.

The final Corner-only rerun passed all eight selected cases and 297 assertions. This included 1:100, 1:200 and 1:500 print checks, winter and summer site plans, the ground and wall checks, and independent Three.js oriented box checks. The minimum combined isotropic box inflation before contact was 105.16 mm. The permanent house-context subject and oracle were also invoked directly and matched.

The minimum separating-axis interval is 136.83 mm for the two pairs nearest the centre. The two outer adjacent pairs give 150.96 mm. These are conservative projected separations. They are distinct from the total amount by which two oriented boxes can be padded symmetrically before they meet.

The permanent house-context adapter checks face axes and cross products for every pair within each of the seven sculptures using the existing 50 mm minimum. It also checks the fan centre's orientation. The ticket test `context-sculptures.test.ts` checks the same geometric constraint by enlarging each oriented box by 25 mm on every side and using the Three.js OBB intersection test. It verifies support reach to each module and common mast anchorage where used. The expanded `context-ground.test.ts` checks the original posed body triangles against every sculpture panel in its local box enlarged by 50 mm. The ground and sculpture run passed 15 cases. The controls remain visual design studies. These checks do not certify wind loading, structural fixings, headroom, electrical design, all non-panel clashes or compliance.

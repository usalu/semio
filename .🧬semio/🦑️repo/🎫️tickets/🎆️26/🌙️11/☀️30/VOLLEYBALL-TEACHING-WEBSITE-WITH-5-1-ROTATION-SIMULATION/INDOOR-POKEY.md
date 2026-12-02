# Indoor pokey

The indoor attack-pokey demonstration uses its own clip. It retains the player's indoor jump approach and landing and closes the right finger group around the strike. At the 1.05 s apex key the fingers bend to the indoor rig's 40° limit and the wrist assumes the beach pokey's orientation. Surrounding keys ease into and out of the contact. The ball meets the middle finger’s proximal interphalangeal knuckle at a centre height of 3.0872 m. The author's calculation uses the capsule endpoint and radius from the middle finger and the indoor ball circumference of 0.66 m.

The site uses one player mesh per discipline. At scale 200 the indoor right hand previously used a single rigid volume that covered the fingers. The asset now reuses its own scale-50 right palm, thumb and finger volumes at scale 200. This makes the existing finger joint visible in every indoor clip rendered at this scale. The poses of the original clips are unchanged. At the contact instant the right hand's world-aligned bounding box changed from 90 × 185 × 67 mm to 105 × 148 × 94 mm along the court X, vertical and court Z axes. The former mitten penetrated the ball by 33.84 mm at the same instant.

## Verification

The NumPy clip-contract oracle checks that the authored ball is tangent to the middle knuckle capsule, its anchor follows the fingers, and the fingers are bent at impact. The staffage evaluator derives the clip projection. The language-agnostic feature covers the approach, knuckle and radius. The contact-resolution test covers both disciplines. All 19 clip-contract Vitest cases passed, including a fresh derivation for both player documents, and the NumPy oracle passed.

The independent Three.js check in `pokey-check.ts` loads the site’s production-detail player, samples the indoor technique timeline at its 2.80 s contact, poses the rendered triangles and measures the closest point on each. The 105.04 mm-radius ball is 108.31 mm from the nearest right finger triangle and 128.14 mm from the palm. The rendered gap is 3.27 mm. The independent full indoor clearance run reported eight timelines, 7,086 snapshots and zero athlete intersections after the hand change.

# Ground Motion

`groundProjection` opts an authored planar ground shape into rest-contour placement with its bone’s world x/z displacement. Elevation coordinates are converted from the bone’s rest frame; front and plan coordinates are authored in rest-world coordinates. Vertical movement and rotation do not move the contour. Paper symbols retain identity placement, and ground layering remains unchanged.

The rendition inventory contained 4,366 Aquarell shadow-blue ground marks and four Manga cast shadows. The three street-lamp `ground-wash-head` shapes are bound to the elevated head and remain ordinary shapes; the other 4,363 Aquarell marks and four Manga cast shadows opt in. Other ground-role geometry, including masonry and walls, remains ordinary geometry.

The evaluation-state fixture exercises the three projections at walking times against Three.js vector calculations. The initial test failed before implementation; subsequent checks are recorded in the ticket closure.

The focused evaluation-state suite passed 9 tests, including the Three.js contour oracle and AJV plus bilingual rendition validation. Local typecheck passed for the five ground-specific files. A separate full style-schema run exceeded its normal time budget; a long-level retry was cancelled after 420 seconds without assertions. Independent rendered ablation showed the running-child midair wash remains at the baseline in elevation and front and retains its plan contour; a city bus wash follows its run.

An independent catalog audit checked all 383 affected renditions and all 4,367 opted-in contours against AJV; all passed.

## Elevation datum

A follow-up screen evaluated all 1,457 opted-in elevation paths in their rest frames and compared each with its prior default-pose placement. The first implementation exposed 124 below-floor contours in 31 Aquarell renditions. Adding the default automatic root height at runtime would have moved eight already-correct contours away from the floor and still left the box carrier's wash about 0.34 m too low. The authored corrections move each affected contour vertically in rest world space while preserving its width, extent and horizontal placement. The sleeping figure's separate bed wash retains its authored 0.28–0.32 m datum at 1:100.

All 124 corrected contours now have their upper edge within 18 mm of ground. At 1:100, the sheep's upper edge moved from −576 mm to +10 mm and the horse's from −1,307 mm to +5 mm. The ground y range of all 1,333 other contours, including the child's jump and city bus, had zero change. Ajv validated all 383 affected rendition documents and 4,367 contours following the corrections. The expanded evaluation-state suite passed all 10 tests, including the Three.js floor and horizontal-travel fixture for the sheep, horse, running child and city bus at every authored scale. Fifteen native elevation strips rendered at their requested scales. Review of the 1:100 sheep and horse walks, child's jump, IV patient and box lift confirmed contact washes near the floor at each phase.

# Broom stroke and three-point crutch gait

## Floor and hand contact

The original sweep inverted the broom head during the forward pass. Its tip entered the floor by 45.64 mm at 0.6 s. The independently tessellated bristle edge entered by as much as 181 mm. The upper grip strayed up to 65.6 mm from the shaft. The corrected sweep keeps the head level, moves the two grips with the shaft and allows the torso and elbows to follow the 223 mm stroke. The brush clears the floor by 52 mm on return.

Both crutch tips originally moved 27.03 mm through their declared plant and floated 3.05–21.57 mm above the floor. The revised gait settles both tips before load transfer and keeps 400 mm of forward travel per cycle. The rig retains the original leg cycle, hand attachments and stick orientation. The ferrules in all six renditions terminate at the corresponding contact points.

Each asset retains chest movement through a full-length, surface-only rib-cage bone. Respiratory motion no longer drives the tool or its supporting limbs.

## Verification

The language-neutral vectors in `sweep-and-crutches-vectors.json` specify the contact window, swing clearance, advance and shaft grip tolerances. `sweep-and-crutches.ts` evaluates native frames at 200 Hz, using Three.js for distance and line measurements. `sweep-and-crutches-mesh.ts` samples the tessellated native contact surfaces at 100 Hz across six renditions and four scales. With the new crutch geometry, the 200 Hz anchor trace shows 0.280 mm maximum planted movement and 0.281 mm maximum absolute height, with 42.6 mm clearance on swing. The 200 Hz sweep trace measured 0.011 mm maximum tip-to-floor error and 0.045 mm maximum grip-to-shaft distance. The final clip explicitly declares the bristle contact during the push and touchdown. Its four foot anchors move at most 0.106 mm. Both initial crutch tips moved at most 0.014 mm during their first 20 ms plant.

The 100 Hz surface trace across all 48 model combinations measured sweep contact between −0.021 and +0.004 mm and crutch contact between −0.396 and −0.083 mm. The three-scale image review covered seven explicit times in elevation and front for Realistic 1:50, Goofy 1:100 and Manga 1:200. The Realistic front projection revealed a space between the flat, view-specific lower shaft and the posed ferrule during swing. At 1:50, 1:100 and 1:200 the shafts and grips now use the same local revolved profiles as their corresponding model; the 1:500 shaft already uses a spatial member.

The full five-second idle retains the authored trunk sway with small compensating right shoulder, elbow and wrist rotations. Maximum measured tip displacement during a four-second resting sample is 0.136 mm on the broom and 0.248 mm on the crutches; both chest surfaces continue to expand. Both assets and all ten alternate renditions pass their schema and native semantic validators. The corresponding animated models replay at representative 1:50 and 1:200 scales with Three.js anchor positions agreeing within 2 × 10⁻¹⁵ m.

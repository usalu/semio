# Pancake defense

The indoor and beach technique pages play a dedicated 2.2-second lunge, right-hand slide and recovery. Each defender braces with the left arm while sliding the extended right hand under the descending ball. At 0.90 seconds into the clip, the back of the hand redirects the ball. The technique timeline plays the entire recovery and holds the clip’s opening and final stances across the feed and finish.

The shared limb solver in `pancake.ts` authors the hand orientation, slide and support poses for both player rigs. The clip contracts measure the ball-centre marker from the posed right hand using each discipline’s radius. The indoor clip extends the articulated fingers of the standard-detail player. The existing sprawl keeps its forearm contact.

## Verification

The NumPy oracle failed on the missing technique clips before implementation. Both complete asset documents now validate against the staffage JSON schema, both catalogs pass the independent Python checks, and all 32 clip-contract and content tests pass. Both dedicated technique-timeline tests pass. They check the clip time, contact clearance, and reversal of vertical travel around the impact event.

The ticket verifier `pancake-check.ts` loads the standard-detail production figures, samples the same technique timelines as the website, applies the figure’s transform to each triangle and uses Three.js to measure the shortest distance from the ball centre to the hand surface at impact. It checks every vertex at 60 Hz across each complete demo, including the final indoor articulated hand geometry.

| Measurement | Indoor | Beach |
|---|---:|---:|
| Event time in demo | 2.650 s | 2.650 s |
| Lowest body vertex over whole demo | 1.05 mm | 2.09 mm |
| Lowest right-hand vertex at impact | 1.85 mm | 2.19 mm |
| Ball-centre height 16 ms before / at / 16 ms after impact | 0.313 / 0.159 / 0.223 m | 0.306 / 0.154 / 0.218 m |
| Ball radius | 105.04 mm | 106.63 mm |
| Closest point on hand surface to ball centre | 105.42 mm | 104.00 mm |

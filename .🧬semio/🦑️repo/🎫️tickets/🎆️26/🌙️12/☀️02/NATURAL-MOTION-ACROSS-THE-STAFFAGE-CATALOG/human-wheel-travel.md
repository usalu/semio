# Human-powered and mobility vehicle travel

|Clip|Travel per action|Placement|
|---|---:|---|
|Wheelchair push cycle|3.832743 m in 3.00 s|1.277581 m/s forward in world space|
|Cyclist pedal cycle|17.090264 m in 4.00 s|4.272566 m/s forward in world space|
|Child scooter glide and brake|3.209422 m in 4.00 s|Authored advance, constant speed to the fender brake at 2.2 s, then constant deceleration to rest|
|Mobility scooter cruise|3.926991 m in 2.40 s|1.636246 m/s forward in world space|
|Cyclist brake and stop|3.416000 m in 1.60 s|Authored advance follows the two braking wheels at every interpolation sample|
|Wheelchair ramp roll|3.832743 m along a 1:12 grade in 3.75 s|3.819504 m horizontal and 0.318292 m vertical per cycle|

The four steady clips hold the vehicle in actor space for scene composition. All four have zero lateral speed. The two braking actions move the entire vehicle and rider together. The child scooter enters at 1.035298 m/s, the tread speed of its preceding five-turn kick. The cyclist pedal clip now includes the eighth full wheel revolution at 4 s. The wheelchair's exact front effective radius is 0.305 × 2/9 m, so nine front turns and two rear turns cover the same distance. The grade angle is arctan(1/12).

The source replay measured 241 times per clip, including a second turn through every looping action. Tread advance, actor placement of steady clips and support heights above the physical ground plane all agreed within 0.0001 mm. The independent model replay in both actor and world space checked 680 bone matrices each, to 1.42 × 10⁻¹⁵. Six-style validation passed 144 projection checks and 432 shared landmark comparisons with zero difference. Native 1:50 tyre mesh heights ranged from 0 to +0.269 mm across the six clips. Styled surfaces ranged from −0.372 mm to +5.031 mm. The largest positive gap is on the Aquarell wheelchair. The Goofy child's double wheels were recentered on their axles and the Manga cycling and scooter tyre contours were fitted at four drawing scales.

The language-neutral reference values are in `human-wheel-expected.json`. Run `human-wheel-travel-replay.ts` for roll, grade, braking kinematics and support meshes. Use `contact-model-replay.ts` with and without `--world` for exported skeleton comparisons and `contact-rendition-replay.ts` for semantic and projection validation. Pass the four asset slugs to either latter script.

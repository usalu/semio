
## Biomechanical notes per clip

- `approach-spike`: left, right, left. First step lands at 0.40 s, a low hop of 0.14 s before the right heel plants at 0.80 s, left foot closes at 0.94 s, take-off at 1.12 s (1.02 s after the first step starts), flight 0.82 s (0.82 m rise), contact at 1.52 s near the apex, landing at 1.94 s. Ball centre 3.09 m above the floor, fingertips about 3.2 m. This is below the 3.3 m the brief names: the standing reach of this figure is 2.43 m.
- `block-jump`: take-off 0.50 s, flight 0.70 s (0.60 m rise), hands pressed forward at the apex 0.85 s, ball centre 2.75 m.
- `float-serve`: release 0.92 s, contact 1.34 s with a firm wrist, the hand stops 0.1 m behind the contact point and holds until 1.65 s.
- `topspin-serve`: release 0.80 s, arch and draw, contact 1.79 s, wrist snap, right foot steps through.
- `jump-serve`: toss from the hitting hand at 0.75 s, take-off 1.53 s, contact 2.01 s (0.07 s after the apex), landing 1.1 m further at 2.35 s.
- `jump-float-serve`: release 0.85 s, take-off 1.27 s, contact 1.52 s at the apex of a 0.33 m rise, no follow-through.
- `overhand-set` and `back-set`: ball in the fingers from 0.50 to 0.57 s (0.07 s), then extension to 0.75 s.
- `bump-set`, `forearm-pass`: contact 0.55 s and 0.50 s. In the pass the arms slope 41 degrees below the horizontal and the hips rise 0.12 m through the contact.
- `dig`: lunge to the right, contact 0.34 s, arms give 0.06 m.
- `sprawl`: 1.1 m lunge with the left foot, contact 0.50 s, both hands on the floor from 0.75 to 1.10 s. It is a deep lunge onto the hands, not a slide onto the chest: the prone slide broke the leg solve and was cut.
- `tip`: two-step plant, take-off 0.66 s, finger push from 1.02 to 1.08 s.
- `celebrate`: hop of 0.13 m (0.42 to 0.74 s), both fists up, fist pump.

## Named poses (8)

`ready-stance`, `spike-contact`, `block-apex`, `float-serve-contact`, `set-contact`, `pass-contact`, `dig-contact`, `standing` (default pose). The other poses are key poses of the clips (`key: true`).

## Known limits

- Timings follow the FIVB coaches manual and the cited kinematic studies as authored estimates. They are not motion capture.
- Between keys the engine interpolates joint angles, so planted feet drift by the amounts in the quality table (worst: sprawl). Hands miss their design target by up to the listed distance at the worst key; the contact instants themselves are keyed exactly.
- `topspin-serve`: the right arm whips at about 18 m/s around 2.35 s during the recovery, after the contact. It is a solver branch change, visible as a quick arm movement.
- The ball is not part of the asset.
- No style renditions besides `realistic`: no catalog-wide test asks for them.

# Manga machinery, chunk 75

The table records schema and runtime validation, geometry counts and maximum envelope differences across views or axes. Clip samples use 0.35 seconds. See the visual review beneath the table.

| Figure | Scale | Shapes (side/front/plan) | Solids | 2D envelope | 3D envelope | Rest silhouette bounds |
|---|---:|---|---:|---:|---:|---:|
| concrete-mixer-truck | 1:50 | 30/30/30 | 30 | 0.4% | 0.7% | 0.0% |
| concrete-mixer-truck | 1:100 | 32/32/32 | 32 | 0.4% | 0.7% | 0.1% |
| concrete-mixer-truck | 1:200 | 29/29/29 | 29 | 0.3% | 0.7% | 0.2% |
| concrete-mixer-truck | 1:500 | 29/29/29 | 29 | 0.3% | 0.7% | 0.1% |
| diesel-generator | 1:50 | 16/16/16 | 16 | 0.6% | 0.6% | 0.0% |
| diesel-generator | 1:100 | 45/45/45 | 45 | 1.0% | 1.0% | 0.0% |
| diesel-generator | 1:200 | 13/13/13 | 13 | 0.8% | 0.8% | 0.0% |
| diesel-generator | 1:500 | 13/13/13 | 13 | 0.8% | 0.8% | 0.0% |
| evaporative-humidifier | 1:50 | 24/24/24 | 24 | 1.0% | 0.1% | 0.0% |
| evaporative-humidifier | 1:100 | 27/27/27 | 27 | 1.0% | 1.0% | 0.0% |
| evaporative-humidifier | 1:200 | 15/15/15 | 15 | 1.0% | 1.0% | 0.0% |
| evaporative-humidifier | 1:500 | volume only | 15 | — | 1.0% | — |
| excavator | 1:50 | 25/25/25 | 25 | 3.1% | 0.6% | 0.0% |
| excavator | 1:100 | 32/32/32 | 32 | 3.1% | 0.2% | 0.0% |
| excavator | 1:200 | 20/20/20 | 20 | 3.1% | 0.1% | 0.0% |
| excavator | 1:500 | 20/20/20 | 20 | 2.8% | 0.1% | 0.0% |

## Pose and clip samples

- concrete-mixer-truck parked-off agitate-at-rest 0.35 s
- diesel-generator idle load-cycle 0.35 s
- evaporative-humidifier wetting drip 0.35 s
- excavator digging dig-cycle 0.35 s

The reworked boom stays within the stowed excavator envelope and follows the digging clip. Front glazing distinguishes the mixer cab, the generator flaps move independently and the humidifier pad remains framed above the sump.

## Scoped catalog check

styles 6, renditions 4, scales 15, manifest rows 4, problems 0, 1.6 s

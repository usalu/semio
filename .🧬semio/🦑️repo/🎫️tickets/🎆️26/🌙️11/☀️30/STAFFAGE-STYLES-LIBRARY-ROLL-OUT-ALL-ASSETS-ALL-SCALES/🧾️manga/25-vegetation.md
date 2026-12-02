# Manga vegetation, chunk 25

The table records schema and runtime validation, geometry counts and maximum envelope differences across views or axes. Clip samples use 0.35 seconds. See the visual review beneath the table.

| Figure | Scale | Shapes (side/front/plan) | Solids | 2D envelope | 3D envelope | Rest silhouette bounds |
|---|---:|---|---:|---:|---:|---:|
| privet-hedge | 1:50 | 58/58/58 | 58 | 1.0% | 0.9% | 0.0% |
| privet-hedge | 1:100 | 26/26/26 | 26 | 1.0% | 0.9% | 0.0% |
| privet-hedge | 1:200 | 12/12/12 | 12 | 0.4% | 0.0% | 0.0% |
| privet-hedge | 1:500 | 11/11/11 | 11 | 1.4% | 0.5% | 0.1% |
| red-oak | 1:50 | 60/60/60 | 60 | 0.1% | 0.1% | 0.0% |
| red-oak | 1:100 | 48/48/48 | 48 | 0.1% | 0.1% | 0.0% |
| red-oak | 1:200 | 32/32/32 | 32 | 0.1% | 0.1% | 0.0% |
| red-oak | 1:500 | 21/21/21 | 21 | 0.5% | 0.1% | 0.1% |
| rhododendron | 1:50 | 99/99/99 | 99 | 0.4% | 0.5% | 0.1% |
| rhododendron | 1:100 | 43/43/43 | 43 | 0.4% | 0.3% | 0.2% |
| rhododendron | 1:200 | 27/27/27 | 27 | 0.8% | 0.7% | 0.3% |
| rhododendron | 1:500 | 16/16/16 | 16 | 0.2% | 0.6% | 0.7% |
| rosemary-bush | 1:50 | 178/178/178 | 178 | 2.2% | 2.0% | 0.9% |
| rosemary-bush | 1:100 | 138/138/138 | 138 | 3.1% | 3.1% | 0.9% |
| rosemary-bush | 1:200 | 82/82/82 | 82 | 3.2% | 3.4% | 0.9% |
| rosemary-bush | 1:500 | 42/42/42 | 42 | 1.0% | 1.8% | 0.9% |
| rowan | 1:50 | 103/103/103 | 103 | 0.0% | 0.1% | 0.0% |
| rowan | 1:100 | 76/76/76 | 76 | 0.1% | 0.1% | 0.1% |
| rowan | 1:200 | 52/52/52 | 52 | 0.2% | 0.3% | 0.2% |
| rowan | 1:500 | 20/20/20 | 20 | 0.2% | 0.4% | 0.1% |

## Pose and clip samples

- privet-hedge windy wind-sway 0.35 s
- red-oak windy wind-sway 0.35 s
- rhododendron flowering-breeze wind-sway 0.35 s
- rosemary-bush windy wind-sway 0.35 s
- rowan fresh-breeze wind-sway 0.35 s

The privet increasingly reads as one clipped wall. The oak keeps its low spanning branches, the rhododendron retains the terminal flower trusses, the rosemary keeps its repeated needles, and the pale rowan sprays carry dark berries. Re-rendering the revised rosemary confirmed the wider leaf spread at 1:200 and 1:500. The alternate poses and clips retained the plants’ support connections.

## Plants

- **privet-hedge**. A long clipped privet wall rises above eight short woody stems. Default pose `calm`.
- **red-oak**. Massive horizontal scaffold branches support the broad, uneven crown of a red oak. Default pose `calm`.
- **rhododendron**. Flower trusses rise above leathery spreading leaf whorls on a many-stemmed shrub. Default pose `flowering-calm`.
- **rosemary-bush**. Upright woody rosemary sprigs carry paired narrow leaves and tiny pale blossoms. Default pose `calm`.
- **rowan**. A slender rowan shows open sprays of pinnate leaves and dark hanging berry clusters. Default pose `late-summer-calm`.

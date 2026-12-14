# Failing rows of the catalog-silhouette gate (Hausdorff above two features, or IoU below 0.92)

Scan: `🧰️sonnet-tests-final/silhouette-scan.ts`, 2026-12-12, all 238 assets of the catalog outside houses, humans and vegetation, all authored scales and views, default pose.

| asset | scale | view | pose | distance (m) | limit (m) | IoU (gate 0.92) |
| --- | --- | --- | --- | --- | --- | --- |
| dairy-cow | 1:50 | elevation | standing-chewing | 0.018562 | 0.015 | 0.99729 |

Only this row fails; the IoU is fine, the outline distance exceeds the limit by 3.6 mm. Houses, people and plants: see the second part below (scanned last).

## Part two: houses, people and plants (complete)

| asset | scale | view | pose | distance (m) | limit (m) |
| --- | --- | --- | --- | --- | --- |
| fig-tree | 1:50 | front | calm | 0.015462 | 0.015 |
| honey-locust | 1:500 | plan | calm | 0.717662 | 0.15 |
| honey-locust | 1:50 | front | calm | 0.050486 | 0.015 |
| corner-football-house | 1:500 | elevation | self-weight | 1.612500 | 0.15 |
| corner-football-house | 1:200 | elevation | self-weight | 1.215000 | 0.06 |
| corner-football-house | 1:100 | elevation | self-weight | 0.765000 | 0.03 |
| corner-football-house | 1:50 | elevation | self-weight | 0.380625 | 0.015 |
| corner-football-house | 1:50 | front | self-weight | 0.016020 | 0.015 |
| courtyard-pool-house | 1:100 | elevation | self-weight | 0.033750 | 0.03 |
| courtyard-pool-house | 1:50 | elevation | self-weight | 0.033750 | 0.015 |
| garden-veranda-house | 1:200 | elevation | self-weight | 0.076485 | 0.06 |
| garden-veranda-house | 1:200 | front | self-weight | 0.075374 | 0.06 |
| garden-veranda-house | 1:100 | elevation | self-weight | 0.077308 | 0.03 |
| garden-veranda-house | 1:100 | front | self-weight | 0.079550 | 0.03 |
| garden-veranda-house | 1:50 | elevation | self-weight | 0.081686 | 0.015 |
| garden-veranda-house | 1:50 | front | self-weight | 0.081406 | 0.015 |
| hillside-badminton-house | 1:50 | elevation | self-weight | 0.020625 | 0.015 |
| hillside-badminton-house | 1:50 | front | self-weight | 0.029168 | 0.015 |
| street-court-house | 1:50 | elevation | self-weight | 0.023865 | 0.015 |
| twin-cantilever-house | 1:500 | front | self-weight | 0.206250 | 0.15 |
| twin-cantilever-house | 1:200 | front | self-weight | 0.202500 | 0.06 |
| twin-cantilever-house | 1:100 | front | self-weight | 0.202500 | 0.03 |
| twin-cantilever-house | 1:50 | front | self-weight | 0.204375 | 0.015 |

Scan end: [{'done': True, 'assets': 152, 'failingRows': 23}]

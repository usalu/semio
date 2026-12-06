# Preparation Stale Image Retry

The GIS2D preparation logged four identical sampling source mismatches and restarted its source admission. The live sampling source changed at 20:33:10 UTC after that process started; the original retry messages do not establish multiple writes. The restarted process advanced. A separate identity schema changed at 20:36:43 UTC; its local recipe retry eventually succeeded and the batch replanned.

The sealed Bun source loader redirects captured module file reads to the held image. A fresh recipe resolver can therefore return a newer source digest while the parent checks the old captured bytes; repeatedly retrying inside the same parent cannot reconcile those generations. The custody check now issues the existing stale-implementation error only when the mismatching row is a file in the recipe source set and the parent-observed digest equals its held captured-source digest. Other input and uncaptured source changes retain bounded concurrent-edit retries.

A neutral fixture tested the classification red-first and independently checked outcomes with SQLite: 1 test, 8 assertions. Existing replay and captured-input tests passed: 6 tests, 35 assertions. No full build or live-process restart was performed for this change.

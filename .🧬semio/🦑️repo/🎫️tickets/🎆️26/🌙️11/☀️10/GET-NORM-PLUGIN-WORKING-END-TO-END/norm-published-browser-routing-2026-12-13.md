# Published Norm Browser Routing

The registered Norm release command previously forwarded the published origin map to Bun without applying it to the browser contexts. All standard and workflow pages now use the same Play acceptance adapter. Exact map, media and modules CDN requests resolve to the corresponding held publication listeners. An expected host without a published mapping errors without requesting that asset from the public origin. Development browser contexts continue to open normally when no publication mapping is supplied. The release-specific target also refuses prototype mode before opening a cohort.

- The new neutral routing test first failed on the missing Norm page integration in `20261213T053858743Z-43437-emvz29`. Run `20261213T053942280Z-44011-iqdq0r` then passed the full registered static suite with 24 tests and 270 assertions. All 56 cases that need a mounted site were skipped.
- Play's independent release listener suite passed 13 tests and 62 assertions in `20261213T053942280Z-44012-ux5vu3`.
- Actual Chromium loaded and validated the original eight WASM bytes through the real Norm driver and a locally held synthetic publication in `20261213T054017980Z-44374-bzrsji`. The listener witnessed the original path and query exactly once. [Reproducible browser witness](🧰️scripts/norm-published-browser-routing.ts)

The release command is `repo run @semio-tech/semio-tech-play:test-release-norm-routes --configuration=release`. A focused run sets `NORM_ROUTE_IDS=din16798`. This routing evidence verifies deployment mechanics. Application behavior against the signed current source cut still awaits the published release cohort.

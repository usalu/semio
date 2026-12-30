# Planar playback performance

The active Chromium fixture uses 10, 50 and 100 walking commuters with moving routes, at a 390 × 844 viewport, three seconds per run. It asserts that the placement count is correct, route coordinates advance and the same placement control remains mounted. The script is `🧪️playback.cjs`; its input is a URL composition and it uses Playwright Chromium.

The original static build achieved elevation 59.5 / 11.0 / 6.1 fps and plan 60.2 / 15.2 / 7.1 fps for 10 / 50 / 100 placements. The final production candidate measured by the coordinator achieved elevation 60.3 / 46.7 / 45.9 fps and plan 60.1 / 53.7 / 44.2 fps respectively. These are sampled frame rates, not a guarantee: 100-actor plan p95 gap was 66.6 ms and animation frames may be delayed when drawing exceeds the budget.

The planar stage updates route positions and accessible coordinates without rebuilding static stage elements for each clock notification; thermal flow retains its prior reactive path. The playground clock now uses the existing 5 ms deferred drawing queue, whose tests cover fair service and stale frame dropping. Export takes its own current composition and time. The coordinator verified scene interactions and exports in Chromium and WebKit and a touch drag on both axes in Chromium.

Focused movement, interaction and frame-budget tests passed (21 tests); the coordinator also ran the full 577-test React suite. Tests and measurements use native fallback because the repository test infrastructure could not load its missing resident module during this session. The stage and clock source were frozen before the candidate build.
